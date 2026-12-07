//! Hub tests for ADR-0032: a connected Teams Personal **Account** serves the **Avatar** of a
//! consumer **Participant** (`8:live:`) in its own Direct **Conversation**s.
//!
//! The Personal Provider is the real `TeamsPersonalLibraryChat` over a scripted page-fetch
//! transport, so its `avatar_photo_fetcher` runs `fetchShortProfile` and the photo proxy.

use super::*;
use std::time::{Duration, SystemTime};
use xbabel_core::SessionHealth;
use xbabel_store::{AvatarCache, AvatarLookup};
use xbabel_teams::participant_avatar::participant_avatar_cache_key;
use xbabel_teams::personal_chat::{PersonalChatsvcPageFetchTransport, TeamsPersonalLibraryChat};
use xbabel_teams::teams_engine::chatsvc;
use xbabel_teams::teams_engine::session::{ApiResponse, Request};

pub(super) const PERSONAL: &str = "teams-personal";
const ME: &str = "8:live:joe";
pub(super) const DIRK: &str = "8:live:.cid.d1d1d1d1d1d1d1d1";
pub(super) const DIRK_CHAT: &str = "19:dirk_joe@unq.gbl.spaces";
pub(super) const DIRK_EMAIL: &str = "dan.sample@example.com";

/// Scripted `teams.live.com` page: one unread Direct with Dirk (unless `without_directs`), a
/// short profile with an `imageUri` for every asked MRI, and a photo proxy whose answer the test
/// changes between runs.
#[derive(Clone)]
pub(super) struct PersonalPage {
    proxy: Arc<Mutex<(u16, serde_json::Value)>>,
    lists_dirk: bool,
}

impl PersonalPage {
    pub(super) fn answering(status: u16, body: serde_json::Value) -> Self {
        Self {
            proxy: Arc::new(Mutex::new((status, body))),
            lists_dirk: true,
        }
    }

    pub(super) fn photo() -> Self {
        // "JPG!" in base64 is "SlBHIQ=="
        Self::answering(
            200,
            serde_json::json!({"base64": "SlBHIQ==", "contentType": "image/jpeg"}),
        )
    }

    /// The Personal **Account** has no Direct of its own, so only other **Account**s'
    /// **Conversation**s can queue a consumer photo against it.
    pub(super) fn without_directs(mut self) -> Self {
        self.lists_dirk = false;
        self
    }

    pub(super) fn answer_proxy_with(&self, status: u16, body: serde_json::Value) {
        *self.proxy.lock().unwrap() = (status, body);
    }

    fn short_profiles(request: &Request) -> serde_json::Value {
        let profiles: Vec<serde_json::Value> = request
            .body
            .as_ref()
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str)
            .map(|mri| {
                serde_json::json!({
                    "mri": mri,
                    "displayName": "Dan Sample",
                    "imageUri": format!("https://substrate.office.com/profile/v1.0/users/{mri}/image/$value?hashKey=''"),
                })
            })
            .collect();
        serde_json::json!({ "value": profiles })
    }
}

impl chatsvc::messages::MessageTransport for PersonalPage {
    async fn send(&self, request: Request) -> chatsvc::Result<ApiResponse> {
        let (status, body) = if request.url.contains("/profilepicturev2") {
            self.proxy.lock().unwrap().clone()
        } else if request.url.contains("/fetchShortProfile") {
            (200, Self::short_profiles(&request))
        } else if request.url.contains("/updates") && !self.lists_dirk {
            (
                200,
                serde_json::json!({"chats": [], "teams": [], "metadata": {"syncToken": "x"}}),
            )
        } else if request.url.contains("/updates") {
            (
                200,
                serde_json::json!({
                    "chats": [{
                        "id": DIRK_CHAT,
                        "isOneOnOne": true,
                        "title": "",
                        "unreadCount": 1,
                        "lastMessage": {"content": "Servus", "imdisplayname": "Dan Sample"},
                        "members": [
                            {"mri": DIRK, "friendlyName": "Dan Sample", "email": DIRK_EMAIL},
                            {"mri": ME, "friendlyName": "Joe"}
                        ]
                    }],
                    "teams": [],
                    "metadata": {"syncToken": "x"}
                }),
            )
        } else {
            (200, serde_json::json!({"messages": []}))
        };
        Ok(ApiResponse {
            status,
            body,
            retry_after: None,
        })
    }
}

pub(super) fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime")
}

pub(super) fn live_personal(
    runtime: &tokio::runtime::Runtime,
    page: &PersonalPage,
) -> TeamsPersonalLibraryChat {
    TeamsPersonalLibraryChat::connected(AccountId(PERSONAL.into()), Vec::new())
        .with_my_user_id(ME)
        .with_live_page_fetch(
            runtime.handle().clone(),
            Arc::new(PersonalChatsvcPageFetchTransport::new(page.clone())),
        )
}

pub(super) fn hub_with_avatar_cache() -> (HubController, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("avatar cache tempdir");
    let store = SqliteHubStore::open_in_memory().expect("in-memory store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot hub");
    hub.set_avatar_cache(AvatarCache::new(dir.path().to_path_buf()));
    (hub, dir)
}

/// Run what the background worker runs: the Provider's fetcher, then apply its answer.
pub(super) fn run_fetch(
    hub: &mut HubController,
    req: &PendingAvatarFetch,
    now: SystemTime,
) -> bool {
    let fetcher = hub
        .provider_avatar_fetcher(req)
        .expect("the Personal Provider supplies the fetcher");
    let outcome = fetcher().map(|photo| {
        photo.map(|(bytes, content_type)| FetchedAvatarBytes {
            bytes,
            content_type,
        })
    });
    hub.apply_avatar_fetch_result(req, outcome, now)
}

pub(super) fn dirk_request() -> AvatarFetchSource {
    AvatarFetchSource::TeamsPersonalUser {
        account_id: AccountId(PERSONAL.into()),
        mri: DIRK.into(),
    }
}

#[test]
fn hub_shows_the_personal_photo_of_a_consumer_direct_on_its_row_and_open_header() {
    let runtime = runtime();
    let page = PersonalPage::photo();
    let (mut hub, _dir) = hub_with_avatar_cache();
    let now = SystemTime::now();
    hub.attach_personal_library_chat(live_personal(&runtime, &page));
    hub.refresh_live_inbox();

    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].source, dirk_request());
    assert_eq!(pending[0].cache_key, participant_avatar_cache_key(DIRK));
    assert!(
        run_fetch(&mut hub, &pending[0], now),
        "a new photo is stored"
    );

    hub.set_section(HubSection::Chats);
    hub.open_conversation(DIRK_CHAT)
        .expect("open the Personal Direct");
    let rows = hub.chat_list_rows();
    let row_image = rows
        .iter()
        .find(|row| row.conversation_id == DIRK_CHAT)
        .and_then(|row| row.image.clone())
        .expect("the row resolves to the stored photo");
    assert_eq!(
        std::fs::read(&row_image).expect("stored photo file"),
        b"JPG!".to_vec()
    );
    let stream = hub.prepared_stream().expect("prepared stream");
    assert_eq!(stream.header_image.as_deref(), Some(row_image.as_str()));
    assert!(hub.take_pending_avatar_fetches(now).is_empty());
}

#[test]
fn hub_waits_for_a_connected_personal_session_before_queueing_consumer_photos() {
    let runtime = runtime();
    let page = PersonalPage::photo();
    let (mut hub, _dir) = hub_with_avatar_cache();
    let now = SystemTime::now();
    hub.attach_personal_library_chat(live_personal(&runtime, &page));
    hub.refresh_live_inbox();
    // The Session drops back to Offline before the first avatar pass.
    hub.attach_personal_library_chat(TeamsPersonalLibraryChat::awaiting_listings(AccountId(
        PERSONAL.into(),
    )));
    assert_eq!(
        hub.chat_provider_health(&AccountId(PERSONAL.into())),
        Some(SessionHealth::Offline)
    );

    assert!(hub.take_pending_avatar_fetches(now).is_empty());
    assert!(hub.take_pending_avatar_fetches(now).is_empty());
    assert_eq!(
        hub.avatar_cache()
            .lookup(&participant_avatar_cache_key(DIRK), now),
        AvatarLookup::Miss,
        "no supplier connected writes no negative marker"
    );

    hub.attach_personal_library_chat(live_personal(&runtime, &page));
    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].source, dirk_request());
}

#[test]
fn hub_backs_off_on_personal_fetch_errors_and_marks_missing_photos_until_refresh() {
    let runtime = runtime();
    let page = PersonalPage::answering(503, serde_json::Value::Null);
    let (mut hub, _dir) = hub_with_avatar_cache();
    let now = SystemTime::now();
    let key = participant_avatar_cache_key(DIRK);
    hub.attach_personal_library_chat(live_personal(&runtime, &page));
    hub.refresh_live_inbox();

    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1);
    assert!(!run_fetch(&mut hub, &pending[0], now));
    assert_eq!(
        hub.avatar_cache().lookup(&key, now),
        AvatarLookup::Miss,
        "an error is not «no photo»"
    );
    assert!(
        hub.take_pending_avatar_fetches(now).is_empty(),
        "5-minute backoff"
    );
    let after_backoff = now + Duration::from_secs(5 * 60 + 1);
    let pending = hub.take_pending_avatar_fetches(after_backoff);
    assert_eq!(pending.len(), 1, "retried after the backoff");

    page.answer_proxy_with(404, serde_json::Value::Null);
    assert!(!run_fetch(&mut hub, &pending[0], after_backoff));
    assert_eq!(
        hub.avatar_cache().lookup(&key, after_backoff),
        AvatarLookup::NegativeHit
    );
    let later = after_backoff + Duration::from_secs(60 * 60);
    assert!(
        hub.take_pending_avatar_fetches(later).is_empty(),
        "the 24h marker holds"
    );

    hub.retry_missing_avatars();
    let pending = hub.take_pending_avatar_fetches(later);
    assert_eq!(pending.len(), 1, "Refresh clears the marker");
    assert_eq!(pending[0].source, dirk_request());
}
