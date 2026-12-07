//! Hub tests for ADR-0032: a consumer **Participant** (`8:live:`) in a Teams Org
//! **Conversation** gets the same **Avatar** as in Teams Personal. The first connected Teams
//! Personal **Account** serves it, never the Org **Account** of the **Conversation**.

use super::avatars_participant::direct;
use super::avatars_personal::{
    DIRK, PersonalPage, dirk_request, hub_with_avatar_cache, live_personal, run_fetch,
    runtime,
};
use super::*;
use std::time::SystemTime;
use xbabel_teams::org_chat::TeamsOrgLibraryChat;
use xbabel_teams::participant_avatar::participant_avatar_cache_key;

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
