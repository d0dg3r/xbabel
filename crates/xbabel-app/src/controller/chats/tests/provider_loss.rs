//! A Teams **Provider** replaced, taken down or removed while chat actions run: every started
//! action still ends, on the message it belongs to (ADR-0038).

use super::open_actions_background::{ADA, org};
use super::*;
use crate::controller::chats::PendingMark;
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

const BOB: &str = "19:bob_me@unq.gbl.spaces";

/// An Org **Provider** without chatsvc: its sends and loads land at once, untaken.
fn snapshot() -> TeamsOrgLibraryChat {
    TeamsOrgLibraryChat::connected(
        org(),
        vec![
            direct_summary(&org(), ADA, ContextKind::Work, 0),
            direct_summary(&org(), BOB, ContextKind::Work, 0),
        ],
    )
    .with_conversation_messages(ADA, vec![ChatLine::plain("m-1", "hi")], 1)
    .with_conversation_messages(BOB, vec![ChatLine::plain("m-2", "yo")], 2)
}

fn org_hub() -> HubController {
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.note_live_session(org(), 9222);
    hub
}

/// Open `conversation_id` and take its load, which starts the mark read.
fn open(hub: &mut HubController, conversation_id: &str) {
    hub.open_account_conversation(&org(), conversation_id)
        .expect("open");
    hub.poll_open_history();
}

#[test]
fn a_replaced_providers_late_answer_never_settles_a_send_of_the_new_one() {
    let mut hub = org_hub();
    hub.attach_chat_provider(Box::new(snapshot()));
    hub.refresh_live_inbox();
    open(&mut hub, ADA);
    hub.send_open_text(ADA, "one").expect("send starts");

    hub.attach_chat_provider(Box::new(snapshot().with_send_error("refused")));
    open(&mut hub, BOB);
    hub.send_open_text(BOB, "two").expect("send starts");
    hub.poll_chat_actions();

    assert_eq!(
        (hub.pending_mark("local-1"), hub.pending_mark("local-2")),
        (None, Some(PendingMark::NotSent))
    );
}
