//! Hub tests for ADR-0032: one **Avatar** per **Participant**, served by the **Account** whose
//! kind matches the **Participant**'s MRI.

use super::*;
use std::time::SystemTime;
use xbabel_core::{ConversationKind, ConversationSummary};
use xbabel_store::AvatarCache;
use xbabel_teams::org_chat::TeamsOrgLibraryChat;
use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

fn test_hub_with_avatar_cache() -> (HubController, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("avatar cache tempdir");
    let store = SqliteHubStore::open_in_memory().expect("in-memory store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot hub");
    hub.set_avatar_cache(AvatarCache::new(dir.path().to_path_buf()));
    (hub, dir)
}

pub(super) fn direct(
    account: &str,
    id: &str,
    title: &str,
    participant_id: &str,
) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId(account.into()),
        context: if account == "teams-org" {
            ContextKind::Work
        } else {
            ContextKind::Personal
        },
        kind: ConversationKind::Direct,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: Some(participant_id.into()),
    }
}

#[test]
fn hub_queues_orgid_participant_of_personal_direct_against_connected_org_account() {
    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    hub.attach_personal_library_chat(TeamsPersonalLibraryChat::connected(
        AccountId("teams-personal".into()),
        vec![direct(
            "teams-personal",
            "19:work-me@unq.gbl.spaces",
            "Joe (Arbeit)",
            "8:orgid:work-oid",
        )],
    ));
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        Vec::new(),
    ));
    hub.refresh_live_inbox();

    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1);
    assert_eq!(
        pending[0].source,
        AvatarFetchSource::TeamsOrgUser {
            account_id: AccountId("teams-org".into()),
            user_id: "work-oid".into(),
        }
    );
}

#[test]
fn hub_leaves_orgid_participant_of_personal_direct_unqueued_and_unmarked_without_connected_org() {
    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    hub.attach_personal_library_chat(TeamsPersonalLibraryChat::connected(
        AccountId("teams-personal".into()),
        vec![direct(
            "teams-personal",
            "19:work-me@unq.gbl.spaces",
            "Joe (Arbeit)",
            "8:orgid:work-oid",
        )],
    ));
    hub.refresh_live_inbox();

    assert!(hub.take_pending_avatar_fetches(now).is_empty());
    assert!(hub.take_pending_avatar_fetches(now).is_empty());

    // No negative marker: the photo is fetched as soon as the Org Session connects.
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        Vec::new(),
    ));
    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1);
    assert_eq!(
        pending[0].source,
        AvatarFetchSource::TeamsOrgUser {
            account_id: AccountId("teams-org".into()),
            user_id: "work-oid".into(),
        }
    );
}

#[test]
fn hub_resolves_one_stored_participant_photo_to_the_same_path_on_org_and_personal_rows() {
    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        vec![direct("teams-org", "19:ada_me@unq.gbl.spaces", "Ada Lovelace", "ada-oid")],
    ));
    hub.attach_personal_library_chat(TeamsPersonalLibraryChat::connected(
        AccountId("teams-personal".into()),
        vec![direct(
            "teams-personal",
            "19:ada-personal@unq.gbl.spaces",
            "Ada (Arbeit)",
            "8:orgid:ada-oid",
        )],
    ));
    hub.refresh_live_inbox();

    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1, "one MRI is fetched once");
    assert!(hub.apply_avatar_fetch_result(
        &pending[0],
        Ok(Some(FetchedAvatarBytes {
            bytes: b"\x89PNG\r\n\x1a\nada".to_vec(),
            content_type: "image/png".into(),
        })),
        now,
    ));

    hub.set_section(HubSection::Chats);
    let rows = hub.chat_list_rows();
    let image_of = |id: &str| {
        rows.iter()
            .find(|row| row.conversation_id == id)
            .and_then(|row| row.image.clone())
    };
    let org_image = image_of("19:ada_me@unq.gbl.spaces");
    assert!(org_image.is_some());
    assert_eq!(image_of("19:ada-personal@unq.gbl.spaces"), org_image);
    assert!(hub.take_pending_avatar_fetches(now).is_empty());
}

#[test]
fn hub_no_longer_reads_participant_photos_under_the_old_teams_org_key() {
    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    hub.avatar_cache()
        .store(
            "teams-org:user:ada-oid",
            b"\x89PNG\r\n\x1a\nold",
            "image/png",
            now,
        )
        .expect("store photo under the Wave 1 key");
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        vec![direct("teams-org", "19:ada_me@unq.gbl.spaces", "Ada Lovelace", "ada-oid")],
    ));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);

    assert_eq!(hub.chat_list_rows()[0].image, None);
    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1, "fetched once more under the new key");
    assert_eq!(
        pending[0].source,
        AvatarFetchSource::TeamsOrgUser {
            account_id: AccountId("teams-org".into()),
            user_id: "ada-oid".into(),
        }
    );
}

#[test]
fn hub_never_queues_bot_or_service_participants_and_keeps_their_monogram() {
    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        vec![direct(
            "teams-org",
            "19:workflows@unq.gbl.spaces",
            "Workflows",
            "28:bot-workflows",
        )],
    ));
    hub.attach_personal_library_chat(TeamsPersonalLibraryChat::connected(
        AccountId("teams-personal".into()),
        vec![direct(
            "teams-personal",
            "19:copilot@unq.gbl.spaces",
            "Copilot",
            "28:service-copilot",
        )],
    ));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);

    assert!(hub.take_pending_avatar_fetches(now).is_empty());
    assert!(hub.chat_list_rows().iter().all(|row| row.image.is_none()));
}
