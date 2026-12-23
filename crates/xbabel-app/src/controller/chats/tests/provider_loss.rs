//! A Teams **Provider** replaced, taken down or removed while chat actions run: every started
//! action still ends, on the message it belongs to (ADR-0038).

use super::open_actions_background::{ADA, hub_with_ada_open, org};
use super::*;
use crate::controller::chats::{HistoryMark, PendingMark};
use xbabel_core::ChatActionOutcome;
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

fn sent(message_id: &str) -> Result<ChatActionOutcome, xbabel_core::ProviderError> {
    Ok(ChatActionOutcome::Sent {
        message_id: message_id.into(),
    })
}

#[test]
fn a_send_in_flight_when_the_session_stops_still_lands() {
    let (mut hub, held) = hub_with_ada_open();
    hub.send_open_text(ADA, "one").expect("send starts");

    hub.stop_teams_account(&org());
    held.release_last(sent("m-9"));
    hub.poll_chat_actions();

    assert_eq!(hub.pending_mark("local-1"), None);
}

#[test]
fn a_send_still_queued_when_the_session_stops_shows_as_not_sent_at_once() {
    let (mut hub, _held) = hub_with_ada_open();
    hub.send_open_text(ADA, "one").expect("send starts");
    hub.send_open_text(ADA, "two").expect("send queues");

    hub.stop_teams_account(&org());

    assert_eq!(
        (hub.pending_mark("local-1"), hub.pending_mark("local-2")),
        (Some(PendingMark::Sending), Some(PendingMark::NotSent))
    );
}

#[test]
fn a_retry_while_the_session_is_stopped_shows_as_not_sent_at_once() {
    let (mut hub, _held) = hub_with_ada_open();
    hub.send_open_text(ADA, "one").expect("send starts");
    hub.send_open_text(ADA, "two").expect("send queues");
    hub.stop_teams_account(&org());

    hub.retry_pending_message("local-2");

    assert_eq!(hub.pending_mark("local-2"), Some(PendingMark::NotSent));
}

#[test]
fn a_history_load_in_flight_when_the_session_stops_ends_as_could_not_load() {
    let (mut hub, _held) = hub_with_ada_open();
    hub.open_account_conversation(&org(), BOB).expect("open");

    hub.stop_teams_account(&org());

    assert_eq!(hub.open_history_mark(), Some(HistoryMark::CouldNotLoad));
}

#[test]
fn removing_an_account_drops_the_providers_it_had_retired() {
    let (mut hub, held) = hub_with_ada_open();
    hub.send_open_text(ADA, "one").expect("send starts");
    hub.attach_chat_provider(Box::new(snapshot()));

    hub.remove_account(&org()).expect("remove");

    assert_eq!(Rc::strong_count(&held), 1, "only the test still holds it");
}

#[test]
fn removing_an_account_drops_its_pending_messages() {
    let (mut hub, _held) = hub_with_ada_open();
    hub.send_open_text(ADA, "one").expect("send starts");

    hub.remove_account(&org()).expect("remove");

    assert_eq!(hub.pending_mark("local-1"), None);
}

#[test]
fn removing_an_account_forgets_its_open_actions_and_mark_reads() {
    let (mut hub, _held) = hub_with_ada_open();
    hub.add_open_reaction(ADA, "m-1", "like").expect("starts");
    hub.open_account_conversation(&org(), BOB).expect("open");

    hub.remove_account(&org()).expect("remove");

    assert!(!hub.has_unfinished_chat_actions(&org()));
}

#[test]
fn a_send_before_the_org_listings_arrive_shows_as_not_sent() {
    let (mut hub, _held) = hub_with_ada_open();
    hub.attach_org_library_chat(TeamsOrgLibraryChat::awaiting_listings(org()));

    hub.send_open_text(ADA, "one").expect("send");
    hub.poll_chat_actions();

    assert_eq!(hub.pending_mark("local-1"), Some(PendingMark::NotSent));
}
