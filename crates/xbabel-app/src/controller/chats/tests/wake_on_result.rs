//! A finished background result wakes the **Hub** through the live event channel, and the
//! **Hub** takes it at once; the tick still takes it without a wake
//! (network-off-the-chat-mutations 08).

use super::*;
use crate::controller::chats::PendingMark;
use crate::controller::session_lifecycle::LiveTeamsBridge;
use xbabel_core::{
    ChatAction, ChatActionOutcome, ChatActionTicket, FinishedChatAction, ProviderError, ResultWaker,
};

const ADA: &str = "19:ada_me@unq.gbl.spaces";

/// The live event channel of `main.rs`, as the **Hub** gets it from its Teams bridge.
struct LiveChannelBridge(tokio::sync::mpsc::UnboundedSender<LiveTeamsEvent>);

impl LiveTeamsBridge for LiveChannelBridge {
    fn attach_session(&mut self, _spec: &TeamsSessionSpec, _port: u16) {}
    fn persist_msal_key(&mut self, _account_id: &AccountId) {}
    fn detach_session(&mut self, _account_id: &AccountId) {}
    fn live_event_sender(&self) -> Option<tokio::sync::mpsc::UnboundedSender<LiveTeamsEvent>> {
        Some(self.0.clone())
    }
}

/// What the test sees of the holding fake: its started work, and the waker it was handed.
#[derive(Default)]
struct Held {
    sends: RefCell<Vec<(ChatActionTicket, String)>>,
    finished: RefCell<Vec<FinishedChatAction>>,
    loads: RefCell<Vec<String>>,
    loaded: RefCell<Vec<(String, Vec<ChatLine>)>>,
    waker: RefCell<ResultWaker>,
}

impl Held {
    /// The **Provider** accepted `text` under `message_id`; `wake` says whether it wakes.
    fn confirm(&self, text: &str, message_id: &str, wake: bool) {
        let ticket = self
            .sends
            .borrow()
            .iter()
            .find(|(_, sent)| sent == text)
            .map(|(ticket, _)| *ticket)
            .expect("send started");
        self.finished.borrow_mut().push(FinishedChatAction {
            ticket,
            result: Ok(ChatActionOutcome::Sent {
                message_id: message_id.into(),
            }),
        });
        if wake {
            self.waker.borrow().wake();
        }
    }

    /// The background load of `conversation_id` finished with `lines`, and wakes the **Hub**.
    fn release_load(&self, conversation_id: &str, lines: Vec<ChatLine>) {
        assert!(self.loads.borrow().iter().any(|id| id == conversation_id));
        self.loaded
            .borrow_mut()
            .push((conversation_id.to_string(), lines));
        self.waker.borrow().wake();
    }
}

/// A **ChatProvider** that holds every started action and load until the test releases it.
struct HoldingProvider {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
    held: Rc<Held>,
}

impl ChatProvider for HoldingProvider {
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

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(Vec::new())
    }

    fn begin_background_latest_messages(&self, conversation_id: &str) -> bool {
        self.held
            .loads
            .borrow_mut()
            .push(conversation_id.to_string());
        true
    }

    fn take_background_latest_messages(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        let (id, lines) = self.held.loaded.borrow_mut().pop()?;
        Some((id, Ok(lines)))
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn begin_chat_action(&mut self, action: ChatAction) -> Option<ChatActionTicket> {
        let mut sends = self.held.sends.borrow_mut();
        let ticket = ChatActionTicket(sends.len() as u64 + 1);
        if let ChatAction::SendText { text, .. } = action {
            sends.push((ticket, text));
        }
        Some(ticket)
    }

    fn take_finished_chat_actions(&mut self) -> Vec<FinishedChatAction> {
        std::mem::take(&mut *self.held.finished.borrow_mut())
    }

    fn set_result_waker(&mut self, waker: ResultWaker) {
        *self.held.waker.borrow_mut() = waker;
    }
}

/// A **Hub** wired to the live event channel, with the **Conversation** with Ada open and its
/// history load still held by the fake.
fn hub_with_ada_opening() -> (HubController, Rc<Held>) {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
    hub.attach_live_teams_bridge(Box::new(LiveChannelBridge(sender)), receiver);
    hub.note_live_session(org.clone(), 9222);
    let held = Rc::new(Held::default());
    hub.attach_chat_provider(Box::new(HoldingProvider {
        account_id: org.clone(),
        conversations: vec![direct_summary(&org, ADA, ContextKind::Work, 0)],
        held: Rc::clone(&held),
    }));
    hub.refresh_live_inbox();
    hub.open_conversation(ADA).expect("open");
    (hub, held)
}

/// Body and mark of every message the open **Conversation** shows.
fn shown(hub: &HubController) -> Vec<(String, Option<PendingMark>)> {
    hub.prepared_stream()
        .expect("open stream")
        .messages
        .into_iter()
        .map(|message| (message.body, message.pending))
        .collect()
}

#[test]
fn a_released_send_wakes_the_hub_once_and_the_wake_confirms_the_pending_message() {
    let (mut hub, held) = hub_with_ada_opening();
    held.release_load(ADA, Vec::new());
    hub.pump_live_teams_events();
    hub.send_open_text(ADA, "ping").expect("send starts");

    held.confirm("ping", "1700000000001", true);

    assert_eq!(hub.pump_live_teams_events(), 1);
    assert_eq!(shown(&hub), vec![("ping".to_string(), None)]);
}

#[test]
fn a_released_history_load_wakes_the_hub_and_the_wake_shows_its_lines() {
    let (mut hub, held) = hub_with_ada_opening();

    held.release_load(ADA, vec![ChatLine::plain("m1", "Hallo")]);

    assert_eq!(hub.pump_live_teams_events(), 1);
    assert_eq!(shown(&hub), vec![("Hallo".to_string(), None)]);
}

#[test]
fn without_a_wake_the_tick_still_confirms_the_pending_message() {
    let (mut hub, held) = hub_with_ada_opening();
    held.release_load(ADA, Vec::new());
    hub.pump_live_teams_events();
    hub.send_open_text(ADA, "ping").expect("send starts");

    held.confirm("ping", "1700000000001", false);
    assert_eq!(hub.pump_live_teams_events(), 0);
    hub.poll_chat_actions();

    assert_eq!(shown(&hub), vec![("ping".to_string(), None)]);
}

#[test]
fn a_provider_attached_before_the_live_bridge_wakes_the_hub_once_the_bridge_is_set() {
    let org = AccountId("teams-org".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let held = Rc::new(Held::default());
    hub.attach_chat_provider(Box::new(HoldingProvider {
        account_id: org.clone(),
        conversations: vec![direct_summary(&org, ADA, ContextKind::Work, 0)],
        held: Rc::clone(&held),
    }));
    let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();

    hub.attach_live_teams_bridge(Box::new(LiveChannelBridge(sender)), receiver);
    held.waker.borrow().wake();

    assert_eq!(hub.pump_live_teams_events(), 1);
}
