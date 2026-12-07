//! Hub tests for ADR-0032: a consumer **Participant** (`8:live:`) in a Teams Org
//! **Conversation** gets the same **Avatar** as in Teams Personal. The first connected Teams
//! Personal **Account** serves it, never the Org **Account** of the **Conversation**.

use super::avatars_participant::direct;
use super::avatars_personal::{
    DIRK, PERSONAL, PersonalPage, dirk_request, hub_with_avatar_cache, live_personal, run_fetch,
    runtime,
};
use super::*;
use std::time::SystemTime;
use xbabel_core::SessionHealth;
use xbabel_store::{AvatarCache, AvatarLookup};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;
use xbabel_teams::participant_avatar::participant_avatar_cache_key;
use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

const ORG: &str = "teams-org";
const DIRK_ORG_CHAT: &str = "19:dirk-federated@unq.gbl.spaces";

fn org_with_federated_dirk() -> TeamsOrgLibraryChat {
    TeamsOrgLibraryChat::connected(
        AccountId(ORG.into()),
        vec![direct(ORG, DIRK_ORG_CHAT, "Dan Sample", DIRK)],
    )
}

fn row_image(hub: &HubController, conversation_id: &str) -> Option<String> {
    hub.chat_list_rows()
        .into_iter()
        .find(|row| row.conversation_id == conversation_id)
        .and_then(|row| row.image)
}

#[test]
fn hub_queues_consumer_participant_of_org_direct_against_connected_personal_account() {
    let runtime = runtime();
    let page = PersonalPage::photo().without_directs();
    let (mut hub, _dir) = hub_with_avatar_cache();
    let now = SystemTime::now();
    hub.attach_org_library_chat(org_with_federated_dirk());
    hub.attach_personal_library_chat(live_personal(&runtime, &page));
    hub.refresh_live_inbox();

    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].source, dirk_request());
    assert_eq!(pending[0].cache_key, participant_avatar_cache_key(DIRK));
    assert!(run_fetch(&mut hub, &pending[0], now), "a new photo is stored");

    hub.set_section(HubSection::Chats);
    let image = row_image(&hub, DIRK_ORG_CHAT).expect("the Org row resolves to the stored photo");
    assert_eq!(
        std::fs::read(&image).expect("stored photo file"),
        b"JPG!".to_vec()
    );
    assert!(hub.take_pending_avatar_fetches(now).is_empty());
}

/// Two passes queue nothing and leave no negative marker: the photo is fetched as soon as a
/// Teams Personal **Session** connects.
fn assert_unqueued_and_unmarked(hub: &mut HubController, now: SystemTime) {
    assert!(hub.take_pending_avatar_fetches(now).is_empty());
    assert!(hub.take_pending_avatar_fetches(now).is_empty());
    assert_eq!(
        hub.avatar_cache()
            .lookup(&participant_avatar_cache_key(DIRK), now),
        AvatarLookup::Miss,
        "no supplier writes no negative marker"
    );
}

#[test]
fn hub_leaves_consumer_participant_of_org_direct_unqueued_without_a_personal_account() {
    let dir = tempfile::tempdir().expect("avatar cache tempdir");
    let store = SqliteHubStore::open_in_memory().expect("in-memory store");
    let org_only = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId(ORG.into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(org_only, Box::new(store)).expect("boot hub");
    hub.set_avatar_cache(AvatarCache::new(dir.path().to_path_buf()));
    hub.attach_org_library_chat(org_with_federated_dirk());
    hub.refresh_live_inbox();

    assert_unqueued_and_unmarked(&mut hub, SystemTime::now());
}

#[test]
fn hub_queues_consumer_participant_of_org_direct_only_once_a_personal_session_connects() {
    let runtime = runtime();
    let page = PersonalPage::photo().without_directs();
    let (mut hub, _dir) = hub_with_avatar_cache();
    let now = SystemTime::now();
    hub.attach_org_library_chat(org_with_federated_dirk());
    hub.attach_personal_library_chat(TeamsPersonalLibraryChat::awaiting_listings(AccountId(
        PERSONAL.into(),
    )));
    hub.refresh_live_inbox();
    assert_eq!(
        hub.chat_provider_health(&AccountId(PERSONAL.into())),
        Some(SessionHealth::Offline)
    );

    assert_unqueued_and_unmarked(&mut hub, now);

    hub.attach_personal_library_chat(live_personal(&runtime, &page));
    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].source, dirk_request());
}
