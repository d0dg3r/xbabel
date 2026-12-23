//! Two **Account**s list the same **Conversation** or **Channel** id: what the user sees and does
//! stays on the **Account** the row was opened on (hub-upstream-ui-ports ticket 20).

use super::stream_message_links::{CHANNEL, DIRECT, GROUP, hub_on};
use super::stream_scroll::{Stream, messages};
use super::*;
use gpui::TestAppContext;
use xbabel_core::{DraftProposal, DraftProposalKind};

const ORG: &str = "teams-org";
const PERSONAL: &str = "teams-personal";

fn account(id: &str) -> AccountId {
    AccountId(id.into())
}

fn open(hub: &mut HubController, on: &str, id: &str) {
    hub.open_account_conversation(&account(on), id)
        .expect("open");
    hub.settle_open_history();
}

/// The open row: its **Account** and its id.
fn open_row(hub: &HubController) -> Option<(&str, &str)> {
    let open = hub.open_thread()?;
    let on = hub.selected_conversation_account.as_ref()?;
    Some((on.0.as_str(), open.conversation_id.as_str()))
}

/// The id of the open line with the words `text`.
fn line(hub: &HubController, text: &str) -> Option<String> {
    let lines = &hub.open_thread()?.lines;
    let found = lines.iter().find(|line| line.body == text)?;
    Some(found.id.clone())
}

/// Every send of `teams-org` fails; the Direct is open there and `lost` could not go out.
fn hub_with_a_failed_message() -> HubController {
    let mut hub = hub_on(ORG, SessionHealth::Connected);
    let row = |id, kind| archive_summary(ORG, ContextKind::Work, id, "Row", kind);
    hub.attach_blocking_chat_provider(Box::new(FakeChat {
        account_id: account(ORG),
        health: SessionHealth::Connected,
        conversations: Ok(vec![
            row(DIRECT, ConversationKind::Direct),
            row(GROUP, ConversationKind::Group),
        ]),
        messages: Ok(messages(0, 3)),
        send_error: Some("refused".into()),
    }));
    open(&mut hub, ORG, DIRECT);
    hub.send_open_text(DIRECT, "lost").expect("send starts");
    let id = line(&hub, "lost").expect("pending line");
    for _ in 0..2500 {
        hub.poll_chat_actions();
        if hub.pending_message_offers_retry(&id) {
            return hub;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    panic!("the send did not fail");
}

#[test]
fn a_failed_message_does_not_show_in_the_row_of_the_other_account() {
    let mut hub = hub_with_a_failed_message();
    open(&mut hub, PERSONAL, DIRECT);
    assert_eq!(line(&hub, "lost"), None);
    open(&mut hub, ORG, DIRECT);
    let back = line(&hub, "lost").expect("still there on its own Account");
    assert!(hub.pending_message_offers_retry(&back));
}

#[test]
fn a_waiting_message_of_one_account_does_not_hold_back_the_other() {
    let mut hub = hub_on(ORG, SessionHealth::Connected);
    hub.send_open_text(DIRECT, "from org").expect("send");
    open(&mut hub, PERSONAL, DIRECT);
    hub.send_open_text(DIRECT, "from personal").expect("send");
    assert_eq!(line(&hub, "from org"), None);
    let sent = line(&hub, "from personal").expect("line");
    assert!(hub.send_has_started(&sent));
}

#[test]
fn a_message_that_arrives_on_one_account_does_not_show_in_the_row_of_the_other() {
    let mut hub = hub_on(PERSONAL, SessionHealth::Connected);
    hub.deliver_chat_line(&account(ORG), DIRECT, ChatLine::plain("900", "for org"));
    assert_eq!(line(&hub, "for org"), None);
    open(&mut hub, PERSONAL, DIRECT);
    assert_eq!(line(&hub, "for org"), None);
    open(&mut hub, ORG, DIRECT);
    assert!(line(&hub, "for org").is_some());
}

/// A reply drafted for the Direct of `teams-personal`, which `teams-org` lists first.
fn hub_with_a_draft() -> HubController {
    let mut hub = hub_on(ORG, SessionHealth::Connected);
    hub.store
        .create_draft(&DraftProposal {
            id: "draft".into(),
            kind: DraftProposalKind::ChatReply,
            context_id: ContextKind::Personal,
            account_id: account(PERSONAL),
            conversation_id: Some(DIRECT.into()),
            body: "On my way".into(),
            event_id: None,
            title: None,
            start_epoch_secs: None,
            end_epoch_secs: None,
            description: None,
            location: None,
        })
        .expect("draft");
    hub
}

#[test]
fn an_accepted_draft_opens_on_the_account_it_was_made_for() {
    let mut hub = hub_with_a_draft();
    hub.accept_draft("draft").expect("accept");
    assert_eq!(open_row(&hub), Some((PERSONAL, DIRECT)));
}

#[test]
fn the_accept_button_leaves_the_draft_on_its_account() {
    let mut app = TestAppContext::single();
    let stream = Stream::on(&mut app, hub_with_a_draft());
    stream.view.update_in(stream.window, |view, window, cx| {
        view.hub.accept_draft("draft").expect("accept");
        view.apply_accepted_draft_prefill(window, cx);
        assert_eq!(open_row(&view.hub), Some((PERSONAL, DIRECT)));
        assert_eq!(view.chat_draft.read(cx).value(), "On my way");
    });
}

#[test]
fn a_draft_whose_account_no_longer_lists_the_conversation_is_not_opened_on_another() {
    let mut hub = hub_with_a_draft();
    hub.cached_conversations
        .retain(|chat| chat.account_id.0 != PERSONAL);
    assert!(hub.accept_draft("draft").is_err());
    assert_eq!(open_row(&hub), Some((ORG, DIRECT)));
}

#[test]
fn a_row_that_fails_to_open_leaves_the_open_row_on_its_account() {
    let mut hub = hub_on(ORG, SessionHealth::Connected);
    hub.chat_providers
        .retain(|provider| provider.account_id().0 != PERSONAL);
    assert!(
        hub.open_account_conversation(&account(PERSONAL), DIRECT)
            .is_err()
    );
    assert_eq!(open_row(&hub), Some((ORG, DIRECT)));
}

#[test]
fn removing_an_account_closes_its_open_row_also_when_another_lists_it() {
    let mut hub = hub_on(ORG, SessionHealth::Connected);
    hub.remove_account(&account(ORG)).expect("remove");
    assert_eq!(hub.open_thread(), None);
}

#[test]
fn removing_an_account_leaves_the_open_row_of_another_open() {
    let mut hub = hub_on(PERSONAL, SessionHealth::Connected);
    hub.remove_account(&account(ORG)).expect("remove");
    assert_eq!(open_row(&hub), Some((PERSONAL, DIRECT)));

    let mut hub = hub_on(PERSONAL, SessionHealth::Connected);
    hub.set_section(HubSection::Channels);
    hub.open_account_channel(&account(PERSONAL), CHANNEL)
        .expect("open");
    hub.remove_account(&account(ORG)).expect("remove");
    assert_eq!(open_row(&hub), Some((PERSONAL, CHANNEL)));
}

#[test]
fn a_draft_shows_above_the_composer_only_on_its_account() {
    let mut hub = hub_with_a_draft();
    assert_eq!(hub.open_conversation_inline_draft(), None);
    open(&mut hub, PERSONAL, DIRECT);
    assert!(hub.open_conversation_inline_draft().is_some());
}
