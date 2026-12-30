//! Teams Org Person avatar and Team/Channel logo fetch + AvatarCache wiring.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_core::{AccountId, ChatProvider};
use xbabel_store::{AvatarCache, AvatarLookup};
use xbabel_teams::org_chat::{
    OrgPhotoBytes, TeamsOrgLibraryChat, fetch_org_profile_photo_bytes, fetch_org_team_photo_bytes,
    org_team_photo_cache_key,
};
use xbabel_teams::participant_avatar::participant_avatar_cache_key;

fn temp_cache_dir(label: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "xbabel-teams-org-photos-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

struct ScriptedResponse {
    status: u16,
    body: Value,
}

struct Canned {
    answers: Mutex<VecDeque<ScriptedResponse>>,
    requests: Mutex<Vec<Request>>,
}

impl Canned {
    fn new(answers: Vec<ScriptedResponse>) -> Self {
        Self {
            answers: Mutex::new(answers.into()),
            requests: Mutex::new(Vec::new()),
        }
    }
}

impl MessageTransport for &Canned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.requests.lock().unwrap().push(request);
        let next = self
            .answers
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(ScriptedResponse {
                status: 200,
                body: json!({}),
            });
        Ok(ApiResponse {
            status: next.status,
            body: next.body,
            retry_after: None,
        })
    }
}

#[derive(Clone)]
struct SharedCanned(Arc<Canned>);

impl MessageTransport for SharedCanned {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        let canned = &*self.0;
        MessageTransport::send(&canned, request).await
    }
}

#[tokio::test]
async fn fetch_org_profile_photo_bytes_returns_decoded_bytes_and_content_type_on_200() {
    // "PNG!" in base64 is "UE5HIQ=="
    let transport = Canned::new(vec![ScriptedResponse {
        status: 200,
        body: json!({ "base64": "UE5HIQ==", "contentType": "image/png" }),
    }]);

    let photo = fetch_org_profile_photo_bytes(&transport, "ada-guid")
        .await
        .expect("200 profile photo should succeed");

    assert_eq!(
        photo,
        Some(OrgPhotoBytes {
            bytes: b"PNG!".to_vec(),
            content_type: "image/png".to_string(),
        })
    );
    let requests = transport.requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].url,
        "https://graph.microsoft.com/v1.0/users/ada-guid/photos/240x240/$value"
    );
    assert!(requests[0].binary, "photo fetch must use binary_get");
}

#[tokio::test]
async fn fetch_org_profile_photo_bytes_returns_none_on_404() {
    let transport = Canned::new(vec![ScriptedResponse {
        status: 404,
        body: json!({ "error": { "code": "ImageNotFound" } }),
    }]);

    let photo = fetch_org_profile_photo_bytes(&transport, "missing-guid")
        .await
        .expect("404 profile photo must return Ok(None), not Err");

    assert_eq!(photo, None);
}

#[tokio::test]
async fn fetch_org_team_photo_bytes_returns_decoded_bytes_on_200() {
    // "JPG!" in base64 is "SlBHISA=" -> wait: "JPG!" is 0x4A 0x50 0x47 0x21 = "SlBHIQ=="
    let transport = Canned::new(vec![ScriptedResponse {
        status: 200,
        body: json!({ "base64": "SlBHIQ==", "contentType": "image/jpeg" }),
    }]);

    let photo = fetch_org_team_photo_bytes(&transport, "team-guid-1")
        .await
        .expect("200 team photo should succeed");

    assert_eq!(
        photo,
        Some(OrgPhotoBytes {
            bytes: b"JPG!".to_vec(),
            content_type: "image/jpeg".to_string(),
        })
    );
    let requests = transport.requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].url,
        "https://graph.microsoft.com/v1.0/groups/team-guid-1/photo/$value"
    );
    assert!(requests[0].binary, "team photo fetch must use binary_get");
}

#[tokio::test]
async fn fetch_org_team_photo_bytes_returns_none_on_404() {
    let transport = Canned::new(vec![ScriptedResponse {
        status: 404,
        body: json!({ "error": { "code": "ImageNotFound" } }),
    }]);

    let photo = fetch_org_team_photo_bytes(&transport, "missing-team")
        .await
        .expect("404 team photo must return Ok(None), not Err");

    assert_eq!(photo, None);
}

#[tokio::test]
async fn fetch_org_profile_photo_bytes_returns_err_on_auth_failure() {
    let transport = Canned::new(vec![ScriptedResponse {
        status: 401,
        body: json!({ "error": { "code": "InvalidAuthenticationToken" } }),
    }]);

    let err = fetch_org_profile_photo_bytes(&transport, "ada-guid")
        .await
        .expect_err("401 profile photo must surface Err");

    assert!(err.message.contains("401"), "got {}", err.message);
}

#[tokio::test]
async fn load_profile_photo_into_cache_stores_image_and_exposes_cached_path() {
    let transport = SharedCanned(Arc::new(Canned::new(vec![
        ScriptedResponse {
            status: 200,
            body: json!({
                "conversations": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                    "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                }]
            }),
        },
        ScriptedResponse {
            status: 200,
            body: json!({ "value": [] }),
        },
        ScriptedResponse {
            status: 200,
            body: json!({ "base64": "UE5HIQ==", "contentType": "image/png" }),
        },
    ])));
    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("provider");

    let dir = temp_cache_dir("profile-hit");
    let cache = AvatarCache::new(dir.clone());
    let now = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    let cached_path = provider
        .load_profile_photo_into_cache(&cache, "19:ada_me@unq.gbl.spaces", "ada-guid", now)
        .expect("load profile photo into cache")
        .expect("200 photo must yield a local file path");

    assert_eq!(std::fs::read(&cached_path).expect("cached file"), b"PNG!");
    assert_eq!(
        provider.supplied_conversation_image("19:ada_me@unq.gbl.spaces"),
        Some(cached_path.clone())
    );

    let request_count_after_first = transport.0.requests.lock().unwrap().len();
    let second = provider
        .load_profile_photo_into_cache(
            &cache,
            "19:ada_me@unq.gbl.spaces",
            "ada-guid",
            now + Duration::from_secs(60),
        )
        .expect("cached hit");
    assert_eq!(second, Some(cached_path));
    assert_eq!(
        transport.0.requests.lock().unwrap().len(),
        request_count_after_first,
        "second call within TTL must hit AvatarCache without re-fetching"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn load_profile_photo_into_cache_marks_404_missing_and_skips_refetch() {
    let transport = SharedCanned(Arc::new(Canned::new(vec![
        ScriptedResponse {
            status: 200,
            body: json!({
                "conversations": [{
                    "id": "19:ada_me@unq.gbl.spaces",
                    "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Ada" },
                    "lastMessage": { "content": "hi", "imdisplayname": "Ada" }
                }]
            }),
        },
        ScriptedResponse {
            status: 200,
            body: json!({ "value": [] }),
        },
        ScriptedResponse {
            status: 404,
            body: json!({ "error": { "code": "ImageNotFound" } }),
        },
    ])));
    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("provider");

    let dir = temp_cache_dir("profile-404");
    let cache = AvatarCache::new(dir.clone());
    let now = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    let first = provider
        .load_profile_photo_into_cache(&cache, "19:ada_me@unq.gbl.spaces", "ada-missing", now)
        .expect("404 must not fail");
    assert_eq!(first, None);
    assert_eq!(
        provider.supplied_conversation_image("19:ada_me@unq.gbl.spaces"),
        None
    );
    assert_eq!(
        cache.lookup(&participant_avatar_cache_key("8:orgid:ada-missing"), now),
        AvatarLookup::NegativeHit
    );

    let request_count = transport.0.requests.lock().unwrap().len();
    let second = provider
        .load_profile_photo_into_cache(
            &cache,
            "19:ada_me@unq.gbl.spaces",
            "ada-missing",
            now + Duration::from_secs(60),
        )
        .expect("negative hit must not fail");
    assert_eq!(second, None);
    assert_eq!(
        transport.0.requests.lock().unwrap().len(),
        request_count,
        "negative-cached user must not be re-fetched within 24h"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn load_profile_photo_into_cache_neither_fetches_nor_keys_bot_participants() {
    let transport = SharedCanned(Arc::new(Canned::new(vec![
        ScriptedResponse {
            status: 200,
            body: json!({
                "conversations": [{
                    "id": "19:workflows@unq.gbl.spaces",
                    "threadProperties": { "productThreadType": "OneToOneChat", "topic": "Workflows" },
                    "lastMessage": { "content": "hi", "imdisplayname": "Workflows" }
                }]
            }),
        },
        ScriptedResponse {
            status: 200,
            body: json!({ "value": [] }),
        },
        ScriptedResponse {
            status: 200,
            body: json!({ "base64": "UE5HIQ==", "contentType": "image/png" }),
        },
    ])));
    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("provider");
    let dir = temp_cache_dir("profile-bot");
    let cache = AvatarCache::new(dir.clone());
    let now = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let request_count = transport.0.requests.lock().unwrap().len();

    let image = provider
        .load_profile_photo_into_cache(
            &cache,
            "19:workflows@unq.gbl.spaces",
            "28:bot-workflows",
            now,
        )
        .expect("a bot is not an error");

    assert_eq!(image, None, "a bot never has an Avatar");
    assert_eq!(
        transport.0.requests.lock().unwrap().len(),
        request_count,
        "no photo request for a bot"
    );
    assert_eq!(
        cache.lookup(&participant_avatar_cache_key("28:bot-workflows"), now),
        AvatarLookup::Miss,
        "no `participant:28:` key, neither photo nor marker"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn load_team_photo_into_cache_populates_matching_channel_summary_image() {
    let transport = SharedCanned(Arc::new(Canned::new(vec![
        ScriptedResponse {
            status: 200,
            body: json!({
                "conversations": [
                    {
                        "id": "19:chan-general@thread.tacv2",
                        "threadProperties": {
                            "threadType": "topic",
                            "topic": "General",
                            "groupId": "team-guid-1"
                        },
                        "lastMessage": { "content": "hello" }
                    },
                    {
                        "id": "19:chan-other@thread.tacv2",
                        "threadProperties": {
                            "threadType": "topic",
                            "topic": "Other",
                            "groupId": "team-guid-2"
                        },
                        "lastMessage": { "content": "world" }
                    }
                ]
            }),
        },
        ScriptedResponse {
            status: 200,
            body: json!({ "base64": "SlBHIQ==", "contentType": "image/jpeg" }),
        },
    ])));
    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("provider");

    let dir = temp_cache_dir("team-hit");
    let cache = AvatarCache::new(dir.clone());
    let now = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    let cached_path = provider
        .load_team_photo_into_cache(&cache, "team-guid-1", now)
        .expect("load team photo")
        .expect("200 team photo must return local file path");

    assert_eq!(std::fs::read(&cached_path).expect("cached file"), b"JPG!");
    assert_eq!(
        cache.lookup(&org_team_photo_cache_key("team-guid-1"), now),
        AvatarLookup::Hit(PathBuf::from(&cached_path))
    );

    let channels = provider.list_channels().expect("channels");
    let general = channels
        .iter()
        .find(|c| c.id == "19:chan-general@thread.tacv2")
        .expect("general channel");
    let other = channels
        .iter()
        .find(|c| c.id == "19:chan-other@thread.tacv2")
        .expect("other channel");
    assert_eq!(general.image.as_deref(), Some(cached_path.as_str()));
    assert_eq!(other.image, None);

    let request_count = transport.0.requests.lock().unwrap().len();
    let second = provider
        .load_team_photo_into_cache(&cache, "team-guid-1", now + Duration::from_secs(60))
        .expect("cached team hit");
    assert_eq!(second, Some(cached_path));
    assert_eq!(
        transport.0.requests.lock().unwrap().len(),
        request_count,
        "second team photo call within TTL must hit AvatarCache"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn load_team_photo_into_cache_marks_404_missing_and_skips_refetch() {
    let transport = SharedCanned(Arc::new(Canned::new(vec![
        ScriptedResponse {
            status: 200,
            body: json!({
                "conversations": [{
                    "id": "19:chan-general@thread.tacv2",
                    "threadProperties": {
                        "threadType": "topic",
                        "topic": "General",
                        "groupId": "team-missing"
                    },
                    "lastMessage": { "content": "hello" }
                }]
            }),
        },
        ScriptedResponse {
            status: 404,
            body: json!({ "error": { "code": "ImageNotFound" } }),
        },
    ])));
    let mut provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("provider");

    let dir = temp_cache_dir("team-404");
    let cache = AvatarCache::new(dir.clone());
    let now = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    let first = provider
        .load_team_photo_into_cache(&cache, "team-missing", now)
        .expect("404 team photo must not fail");
    assert_eq!(first, None);
    assert_eq!(
        cache.lookup(&org_team_photo_cache_key("team-missing"), now),
        AvatarLookup::NegativeHit
    );
    let channels = provider.list_channels().expect("channels");
    assert_eq!(channels[0].image, None);

    let request_count = transport.0.requests.lock().unwrap().len();
    let second = provider
        .load_team_photo_into_cache(&cache, "team-missing", now + Duration::from_secs(60))
        .expect("negative team hit must not fail");
    assert_eq!(second, None);
    assert_eq!(
        transport.0.requests.lock().unwrap().len(),
        request_count,
        "negative-cached team must not be re-fetched within 24h"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn channel_summary_carries_team_id_and_avatar_photo_fetcher_uses_live_transport() {
    use xbabel_core::ProviderPhotoKind;

    let transport = SharedCanned(Arc::new(Canned::new(vec![
        ScriptedResponse {
            status: 200,
            body: json!({
                "conversations": [{
                    "id": "19:chan-general@thread.tacv2",
                    "threadProperties": {
                        "threadType": "topic",
                        "topic": "General",
                        "groupId": "11111111-2222-3333-4444-555555555555"
                    },
                    "lastMessage": { "content": "hello" }
                }]
            }),
        },
        ScriptedResponse {
            status: 200,
            body: json!({ "base64": "UE5HIQ==", "contentType": "image/png" }),
        },
        ScriptedResponse {
            status: 200,
            body: json!({ "base64": "SlBHIQ==", "contentType": "image/jpeg" }),
        },
    ])));
    let provider = TeamsOrgLibraryChat::fetch_with_transport(
        transport.clone(),
        AccountId("teams-org".into()),
        "emea",
        "8:orgid:me",
    )
    .await
    .expect("provider");

    let channels = provider.list_channels().expect("channels");
    assert_eq!(channels.len(), 1);
    assert_eq!(
        channels[0].team_id.as_deref(),
        Some("11111111-2222-3333-4444-555555555555")
    );

    let user_fetcher = provider
        .avatar_photo_fetcher(ProviderPhotoKind::User, "ada-guid")
        .expect("live provider must supply user photo fetcher");
    let team_fetcher = provider
        .avatar_photo_fetcher(
            ProviderPhotoKind::Team,
            "11111111-2222-3333-4444-555555555555",
        )
        .expect("live provider must supply team photo fetcher");

    let user_result = tokio::task::spawn_blocking(user_fetcher)
        .await
        .expect("join user fetch")
        .expect("user fetch ok");
    assert_eq!(
        user_result,
        Some((b"PNG!".to_vec(), "image/png".to_string()))
    );

    let team_result = tokio::task::spawn_blocking(team_fetcher)
        .await
        .expect("join team fetch")
        .expect("team fetch ok");
    assert_eq!(
        team_result,
        Some((b"JPG!".to_vec(), "image/jpeg".to_string()))
    );
}

#[test]
fn merge_channels_from_team_layout_populates_team_id_and_title() {
    use std::collections::HashMap;
    use xbabel_teams::org_chat::merge_channels_from_team_layout;
    use xbabel_teams::teams_engine::chatsvc::{ChannelLayout, TeamLayout, TeamRights};

    let account = AccountId("teams:org:4".into());
    let mut channels = Vec::new();
    let mut channel_team_ids = HashMap::new();
    let teams = vec![TeamLayout {
        team_id: "19:team-root@thread.tacv2".into(),
        display_name: Some("Platform".into()),
        group_id: Some("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee".into()),
        hidden: false,
        copy_blocked: false,
        rights: TeamRights::default(),
        channels: vec![ChannelLayout {
            channel_id: "19:chan-1@thread.tacv2".into(),
            display_name: Some("General".into()),
            general: true,
            hidden: false,
            tabs: Vec::new(),
            notifications: None,
            followed: true,
            substrate_group_id: None,
        }],
    }];

    merge_channels_from_team_layout(&mut channels, &mut channel_team_ids, &account, &teams);

    assert_eq!(channels.len(), 1);
    assert_eq!(channels[0].title, "Platform · General");
    assert_eq!(
        channels[0].team_id.as_deref(),
        Some("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee")
    );
    assert_eq!(
        channel_team_ids
            .get("19:chan-1@thread.tacv2")
            .map(String::as_str),
        Some("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee")
    );
}

#[tokio::test]
async fn fetch_org_profile_photo_falls_back_to_teams_mt_profilepicturev2() {
    use xbabel_teams::org_chat::fetch_org_profile_photo_bytes_with_region;

    let transport = Arc::new(Canned::new(vec![ScriptedResponse {
        status: 200,
        body: json!({
            "base64": "TVRKUEc=",
            "contentType": "image/jpeg"
        }),
    }]));

    let photo = fetch_org_profile_photo_bytes_with_region(
        SharedCanned(transport.clone()),
        "8:live:.cid.abc",
        "emea",
    )
    .await
    .expect("mt fallback ok")
    .expect("photo present");

    assert_eq!(photo.bytes, b"MTJPG");
    assert_eq!(photo.content_type, "image/jpeg");
    let reqs = transport.requests.lock().unwrap();
    assert_eq!(
        reqs[0].url,
        "https://teams.cloud.microsoft/api/mt/emea/beta/users/8:live:.cid.abc/profilepicturev2?size=HR96x96"
    );
}

#[tokio::test]
async fn fetch_org_profile_photo_propagates_transient_mt_error_instead_of_marking_missing() {
    use xbabel_teams::org_chat::fetch_org_profile_photo_bytes_with_region;

    let transport = Arc::new(Canned::new(vec![
        ScriptedResponse {
            status: 404,
            body: json!({}),
        },
        ScriptedResponse {
            status: 404,
            body: json!({}),
        },
        ScriptedResponse {
            status: 503,
            body: json!({}),
        },
    ]));

    let result = fetch_org_profile_photo_bytes_with_region(
        SharedCanned(transport),
        "11111111-2222-3333-4444-555555555555",
        "emea",
    )
    .await;

    assert!(
        result.is_err(),
        "transient HTTP 503 from MT profilepicturev2 must return Err so callers back off instead of caching .missing for 24h"
    );
}

#[tokio::test]
async fn fetch_org_profile_photo_falls_through_graph_401_to_mt_profilepicturev2() {
    use xbabel_teams::org_chat::fetch_org_profile_photo_bytes_with_region;

    let transport = Arc::new(Canned::new(vec![
        ScriptedResponse {
            status: 401,
            body: json!({}),
        },
        ScriptedResponse {
            status: 200,
            body: json!({
                "base64": "TVRKUEc=",
                "contentType": "image/jpeg"
            }),
        },
    ]));

    let photo = fetch_org_profile_photo_bytes_with_region(
        SharedCanned(transport.clone()),
        "11111111-2222-3333-4444-555555555555",
        "emea",
    )
    .await
    .expect("mt fallthrough ok")
    .expect("photo present");

    assert_eq!(photo.bytes, b"MTJPG");
    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 2);
    assert!(reqs[0].url.contains("graph.microsoft.com/v1.0/users/"));
    assert!(reqs[1].url.contains("/profilepicturev2?size=HR96x96"));
}
