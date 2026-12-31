//! Edit, delete, reaction and the other actions on the open **Conversation** start through the
//! chat action pair and return at once (network-off-the-chat-mutations 09).

use super::*;
use std::collections::VecDeque;
use xbabel_core::{
    ChatAction, ChatActionOutcome, ChatActionTicket, FinishedChatAction, ProviderError,
};

pub(super) const ADA: &str = "19:ada_me@unq.gbl.spaces";
pub(super) const BOB: &str = "19:bob_me@unq.gbl.spaces";

type Load = (String, Result<Vec<ChatLine>, ProviderError>);

/// What the test sees of the holding fake: blocking calls, started loads and actions.
#[derive(Default)]
pub(super) struct Held {
    pub(super) blocking: RefCell<Vec<&'static str>>,
    pub(super) loads: RefCell<Vec<String>>,
    pub(super) finished_loads: RefCell<VecDeque<Load>>,
    pub(super) actions: RefCell<Vec<(ChatActionTicket, ChatAction)>>,
    finished_actions: RefCell<Vec<FinishedChatAction>>,
}

impl Held {
    /// The **Provider** finished the last started action with `result`.
    pub(super) fn release_last(&self, result: Result<ChatActionOutcome, ProviderError>) {
        self.release_action(self.actions.borrow().len() - 1, result);
    }

    /// The **Provider** finished the started action at `at` with `result`.
    pub(super) fn release_action(
        &self,
        at: usize,
        result: Result<ChatActionOutcome, ProviderError>,
    ) {
        let (ticket, _) = self.actions.borrow()[at].clone();
        self.finished_actions
            .borrow_mut()
            .push(FinishedChatAction { ticket, result });
    }
}

/// A **ChatProvider** that holds every background load and action until the test releases it.
pub(super) struct HoldingActions {
    pub(super) account_id: AccountId,
    pub(super) conversations: Vec<ConversationSummary>,
    pub(super) held: Rc<Held>,
}

impl HoldingActions {
    fn blocked(&self, method: &'static str) -> Result<(), ProviderError> {
        self.held.blocking.borrow_mut().push(method);
        Ok(())
    }
}

impl ChatProvider for HoldingActions {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> xbabel_core::SessionHealth {
        xbabel_core::SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(self.conversations.clone())
    }

    fn has_conversation_list(&self) -> bool {
        true
    }

    /// Stands for Teams Org, which offers everything and can restore a delete.
    fn message_action_support(&self) -> xbabel_core::MessageActionSupport {
        xbabel_core::MessageActionSupport::ALL
    }

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        self.held.blocking.borrow_mut().push("latest_messages");
        Ok(Vec::new())
    }

    fn open_stream(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        self.held.blocking.borrow_mut().push("open_stream");
        Ok(Vec::new())
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        self.blocked("send_text")
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        self.blocked("mark_read")
    }

    fn edit_message(&mut self, _: &str, _: &str, _: &str) -> Result<(), ProviderError> {
        self.blocked("edit_message")
    }

    fn soft_delete_message(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        self.blocked("soft_delete_message")
    }

    fn undo_delete_message(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        self.blocked("undo_delete_message")
    }

    fn add_reaction(&mut self, _: &str, _: &str, _: &str) -> Result<(), ProviderError> {
        self.blocked("add_reaction")
    }

    fn send_gif(&mut self, _: &str, _: &str, _: &str) -> Result<(), ProviderError> {
        self.blocked("send_gif")
    }

    fn invoke_card_action(
        &mut self,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<(), ProviderError> {
        self.blocked("invoke_card_action")
    }

    fn cancel_scheduled_message(&mut self, _: &str) -> Result<(), ProviderError> {
        self.blocked("cancel_scheduled_message")
    }

    fn begin_background_latest_messages(&self, conversation_id: &str) -> bool {
        self.held
            .loads
            .borrow_mut()
            .push(conversation_id.to_string());
        true
    }

    fn take_background_latest_messages(&self) -> Option<Load> {
        self.held.finished_loads.borrow_mut().pop_front()
    }

    fn begin_chat_action(&mut self, action: ChatAction) -> Option<ChatActionTicket> {
        let ticket = ChatActionTicket::next();
        self.held.actions.borrow_mut().push((ticket, action));
        Some(ticket)
    }

    fn take_finished_chat_actions(&mut self) -> Vec<FinishedChatAction> {
        std::mem::take(&mut *self.held.finished_actions.borrow_mut())
    }
}

pub(super) fn org() -> AccountId {
    AccountId("teams-org".into())
}

/// A **Hub** with a Teams Org **Account** whose Provider holds every load and action, and
/// Ada's **Conversation** open with its first load taken.
pub(super) fn hub_with_ada_open() -> (HubController, Rc<Held>) {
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
    let held = Rc::new(Held::default());
    hub.attach_chat_provider(Box::new(HoldingActions {
        account_id: org(),
        conversations: vec![
            direct_summary(&org(), ADA, ContextKind::Work, 0),
            direct_summary(&org(), BOB, ContextKind::Work, 0),
        ],
        held: Rc::clone(&held),
    }));
    hub.refresh_live_inbox();
    hub.open_account_conversation(&org(), ADA).expect("open");
    held.finished_loads
        .borrow_mut()
        .push_back((ADA.to_string(), Ok(vec![ChatLine::plain("m-1", "hi")])));
    hub.poll_open_history();
    hub.poll_chat_actions();
    held.blocking.borrow_mut().clear();
    held.loads.borrow_mut().clear();
    held.actions.borrow_mut().clear();
    (hub, held)
}

#[test]
fn editing_a_message_returns_without_the_blocking_edit_and_starts_it_in_the_background() {
    let (mut hub, held) = hub_with_ada_open();

    hub.edit_open_message(ADA, "m-1", "hello").expect("edit");

    assert!(
        held.blocking.borrow().is_empty(),
        "{:?}",
        held.blocking.borrow()
    );
    assert_eq!(
        held.actions
            .borrow()
            .last()
            .map(|(_, action)| action.clone()),
        Some(ChatAction::EditMessage {
            conversation_id: ADA.into(),
            message_id: "m-1".into(),
            text: "hello".into(),
        })
    );
}

#[test]
fn deleting_a_message_returns_without_the_blocking_delete_and_starts_it_in_the_background() {
    let (mut hub, held) = hub_with_ada_open();

    hub.soft_delete_open_message(ADA, "m-1").expect("delete");

    assert!(
        held.blocking.borrow().is_empty(),
        "{:?}",
        held.blocking.borrow()
    );
    assert_eq!(
        held.actions
            .borrow()
            .last()
            .map(|(_, action)| action.clone()),
        Some(ChatAction::DeleteMessage {
            conversation_id: ADA.into(),
            message_id: "m-1".into(),
        })
    );
}

#[test]
fn undoing_a_delete_returns_without_the_blocking_undo_and_starts_it_in_the_background() {
    let (mut hub, held) = hub_with_ada_open();

    hub.undo_delete_open_message(ADA, "m-1").expect("undo");

    assert!(
        held.blocking.borrow().is_empty(),
        "{:?}",
        held.blocking.borrow()
    );
    assert_eq!(
        held.actions
            .borrow()
            .last()
            .map(|(_, action)| action.clone()),
        Some(ChatAction::UndoDeleteMessage {
            conversation_id: ADA.into(),
            message_id: "m-1".into(),
        })
    );
}

#[test]
fn adding_a_reaction_returns_without_the_blocking_reaction_and_starts_it_in_the_background() {
    let (mut hub, held) = hub_with_ada_open();

    hub.add_open_reaction(ADA, "m-1", "like").expect("react");

    assert!(
        held.blocking.borrow().is_empty(),
        "{:?}",
        held.blocking.borrow()
    );
    assert_eq!(
        held.actions
            .borrow()
            .last()
            .map(|(_, action)| action.clone()),
        Some(ChatAction::AddReaction {
            conversation_id: ADA.into(),
            message_id: "m-1".into(),
            reaction: "like".into(),
        })
    );
}

#[test]
fn sending_a_gif_returns_without_the_blocking_send_and_starts_it_in_the_background() {
    let (mut hub, held) = hub_with_ada_open();

    hub.send_open_gif(ADA, "https://media0.giphy.com/media/a/giphy.gif", "Wave")
        .expect("gif");

    assert!(
        held.blocking.borrow().is_empty(),
        "{:?}",
        held.blocking.borrow()
    );
    assert_eq!(
        held.actions
            .borrow()
            .last()
            .map(|(_, action)| action.clone()),
        Some(ChatAction::SendGif {
            conversation_id: ADA.into(),
            gif_url: "https://media0.giphy.com/media/a/giphy.gif".into(),
            title: "Wave".into(),
        })
    );
}

#[test]
fn a_card_action_returns_without_the_blocking_invoke_and_starts_it_in_the_background() {
    let (mut hub, held) = hub_with_ada_open();

    hub.invoke_open_card_action(ADA, "m-1", "messageback", r#"{"ok":true}"#)
        .expect("card");

    assert!(
        held.blocking.borrow().is_empty(),
        "{:?}",
        held.blocking.borrow()
    );
    assert_eq!(
        held.actions
            .borrow()
            .last()
            .map(|(_, action)| action.clone()),
        Some(ChatAction::InvokeCardAction {
            conversation_id: ADA.into(),
            message_id: "m-1".into(),
            action_name: "messageback".into(),
            action_value_json: r#"{"ok":true}"#.into(),
        })
    );
}

fn later_to_ada() -> xbabel_core::ScheduledMessage {
    xbabel_core::ScheduledMessage {
        id: "d/1".into(),
        account_id: org(),
        conversation_or_channel_id: ADA.into(),
        body: "later".into(),
        send_at_epoch_secs: 1_700_000_000,
    }
}

#[test]
fn cancelling_a_scheduled_message_returns_without_the_blocking_cancel_and_starts_it_in_the_background()
 {
    let (mut hub, held) = hub_with_ada_open();
    hub.remember_scheduled_message(later_to_ada());

    hub.cancel_scheduled_message(&org(), "d/1").expect("cancel");

    assert!(
        held.blocking.borrow().is_empty(),
        "{:?}",
        held.blocking.borrow()
    );
    assert_eq!(
        held.actions
            .borrow()
            .last()
            .map(|(_, action)| action.clone()),
        Some(ChatAction::CancelScheduledMessage {
            scheduled_message_id: "d/1".into(),
        })
    );
}

#[test]
fn a_released_edit_starts_one_background_reload_of_the_open_conversation() {
    let (mut hub, held) = hub_with_ada_open();
    hub.edit_open_message(ADA, "m-1", "hello").expect("edit");

    held.release_last(Ok(ChatActionOutcome::Done));
    hub.poll_chat_actions();

    assert_eq!(*held.loads.borrow(), vec![ADA.to_string()]);
    assert!(
        held.blocking.borrow().is_empty(),
        "{:?}",
        held.blocking.borrow()
    );
}

#[test]
fn a_refused_edit_sets_the_chat_notice_with_the_providers_text() {
    let (mut hub, held) = hub_with_ada_open();
    hub.edit_open_message(ADA, "m-1", "hello").expect("edit");

    held.release_last(Err(ProviderError::new("Bearbeiten abgelehnt")));
    hub.poll_chat_actions();

    assert_eq!(hub.chat_error(), Some("Bearbeiten abgelehnt"));
    assert!(held.loads.borrow().is_empty(), "{:?}", held.loads.borrow());
}

#[test]
fn a_finished_edit_of_a_conversation_no_longer_open_reloads_nothing() {
    let (mut hub, held) = hub_with_ada_open();
    hub.edit_open_message(ADA, "m-1", "hello").expect("edit");
    hub.open_account_conversation(&org(), BOB)
        .expect("open Bob");
    held.loads.borrow_mut().clear();

    held.release_last(Ok(ChatActionOutcome::Done));
    hub.poll_chat_actions();

    assert!(held.loads.borrow().is_empty(), "{:?}", held.loads.borrow());
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.clone()),
        Some(BOB.to_string())
    );
}

#[test]
fn a_released_cancel_forgets_the_scheduled_message() {
    let (mut hub, held) = hub_with_ada_open();
    hub.remember_scheduled_message(later_to_ada());
    hub.cancel_scheduled_message(&org(), "d/1").expect("cancel");

    held.release_last(Ok(ChatActionOutcome::Done));
    hub.poll_chat_actions();

    assert!(hub.scheduled_messages().is_empty());
}

#[test]
fn an_edit_finished_while_the_open_load_runs_shows_the_lines_after_the_edit() {
    let (mut hub, held) = hub_with_ada_open();
    hub.retry_open_history();
    hub.edit_open_message(ADA, "m-1", "hello").expect("edit");
    held.release_last(Ok(ChatActionOutcome::Done));
    hub.poll_chat_actions();

    held.finished_loads
        .borrow_mut()
        .push_back((ADA.to_string(), Ok(vec![ChatLine::plain("m-1", "hi")])));
    hub.poll_open_history();
    held.finished_loads
        .borrow_mut()
        .push_back((ADA.to_string(), Ok(vec![ChatLine::plain("m-1", "hello")])));
    hub.poll_open_history();

    let bodies: Vec<String> = hub
        .open_thread()
        .expect("open")
        .lines
        .iter()
        .map(|line| line.body.clone())
        .collect();
    assert_eq!(bodies, ["hello"]);
}
