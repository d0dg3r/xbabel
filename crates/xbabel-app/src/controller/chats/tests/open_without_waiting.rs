//! Opening a **Conversation** or a **Channel** returns at once: the held lines show with a
//! loading mark and the latest messages load in the background (network-off-the-chat-mutations 03).

use super::*;
use crate::controller::chats::HistoryMark;
use std::collections::VecDeque;
use xbabel_core::{ChatAction, ChatActionTicket, FinishedChatAction, ProviderError};

const ADA: &str = "19:ada_me@unq.gbl.spaces";
const BOB: &str = "19:bob_me@unq.gbl.spaces";

type Load = (String, Result<Vec<ChatLine>, ProviderError>);

/// What the test sees of the holding fake: blocking calls, started loads and actions.
#[derive(Default)]
struct Held {
    blocking: RefCell<Vec<&'static str>>,
    loads: RefCell<Vec<String>>,
    finished_loads: RefCell<VecDeque<Load>>,
    actions: RefCell<Vec<(ChatActionTicket, ChatAction)>>,
    finished_actions: RefCell<Vec<FinishedChatAction>>,
}

impl Held {
    fn release_load(&self, conversation_id: &str, result: Result<Vec<ChatLine>, ProviderError>) {
        self.finished_loads
            .borrow_mut()
            .push_back((conversation_id.to_string(), result));
    }
}

/// A **ChatProvider** that holds every background load and action until the test releases it.
struct HoldingOpens {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
    channels: Vec<ChannelSummary>,
    held: Rc<Held>,
}

impl ChatProvider for HoldingOpens {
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

    fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
        Ok(self.channels.clone())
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
        self.held.blocking.borrow_mut().push("send_text");
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        self.held.blocking.borrow_mut().push("mark_read");
        Ok(())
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
        let mut actions = self.held.actions.borrow_mut();
        let ticket = ChatActionTicket(actions.len() as u64 + 1);
        actions.push((ticket, action));
        Some(ticket)
    }

    fn take_finished_chat_actions(&mut self) -> Vec<FinishedChatAction> {
        std::mem::take(&mut *self.held.finished_actions.borrow_mut())
    }
}

/// A **Hub** with a Teams Org **Account** whose Provider holds every load and action.
fn hub_with_holding_provider() -> (HubController, Rc<Held>) {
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
    hub.note_live_session(org.clone(), 9222);
    let held = Rc::new(Held::default());
    hub.attach_chat_provider(Box::new(HoldingOpens {
        account_id: org.clone(),
        conversations: vec![
            direct_summary(&org, ADA, ContextKind::Work, 2),
            direct_summary(&org, BOB, ContextKind::Work, 0),
        ],
        channels: vec![channel_summary(&org, "19:general@thread.tacv2", 1)],
        held: Rc::clone(&held),
    }));
    hub.refresh_live_inbox();
    held.blocking.borrow_mut().clear();
    (hub, held)
}

/// A line from Ada as the Teams Org live connection delivers it.
fn live_line(hub: &mut HubController, conversation_id: &str, message_id: &str, body: &str) {
    use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};
    hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
        account_id: AccountId("teams-org".into()),
        event: MessageEvent {
            resource_type: "NewMessage".into(),
            kind: EventKind::NewMessage,
            conversation_id: Some(conversation_id.into()),
            message_id: Some(message_id.into()),
            received_at: chrono::DateTime::from_timestamp(1_700_000_009, 0).expect("time"),
        },
        line: Some(ChatLine::plain(message_id, body)),
    });
}

fn org() -> AccountId {
    AccountId("teams-org".into())
}

/// The bodies the open **Conversation** or **Channel** shows.
fn shown(hub: &HubController) -> Vec<String> {
    hub.prepared_stream()
        .expect("open stream")
        .messages
        .into_iter()
        .map(|message| message.body)
        .collect()
}

#[test]
fn opening_returns_without_blocking_calls_and_shows_held_lines_with_the_loading_mark() {
    let (mut hub, held) = hub_with_holding_provider();
    live_line(&mut hub, ADA, "m-0", "held");

    hub.open_account_conversation(&org(), ADA).expect("open");

    assert!(
        held.blocking.borrow().is_empty(),
        "{:?}",
        held.blocking.borrow()
    );
    assert_eq!(shown(&hub), vec!["held".to_string()]);
    assert_eq!(hub.open_history_mark(), Some(HistoryMark::Loading));
}

#[test]
fn a_released_history_load_replaces_the_loading_mark_with_the_lines() {
    let (mut hub, held) = hub_with_holding_provider();
    hub.open_account_conversation(&org(), ADA).expect("open");

    held.release_load(
        ADA,
        Ok(vec![
            ChatLine::plain("m-1", "first"),
            ChatLine::plain("m-2", "second"),
        ]),
    );
    assert!(hub.poll_open_history());

    assert_eq!(shown(&hub), vec!["first".to_string(), "second".to_string()]);
    assert_eq!(hub.open_history_mark(), None);
}

#[test]
fn a_late_load_of_a_closed_conversation_keeps_the_open_one_and_shows_on_the_next_open() {
    let (mut hub, held) = hub_with_holding_provider();
    hub.open_account_conversation(&org(), ADA)
        .expect("open Ada");
    hub.open_account_conversation(&org(), BOB)
        .expect("open Bob");
    live_line(&mut hub, BOB, "b-1", "from Bob");

    held.release_load(ADA, Ok(vec![ChatLine::plain("a-1", "from Ada")]));
    hub.poll_open_history();

    assert_eq!(hub.open_thread().expect("open").conversation_id, BOB);
    assert_eq!(shown(&hub), vec!["from Bob".to_string()]);

    hub.open_account_conversation(&org(), ADA)
        .expect("open Ada again");
    assert_eq!(shown(&hub), vec!["from Ada".to_string()]);
}

#[test]
fn a_failed_history_load_shows_could_not_load_and_retry_starts_one_new_load() {
    let (mut hub, held) = hub_with_holding_provider();
    hub.open_account_conversation(&org(), ADA).expect("open");
    held.release_load(ADA, Err(ProviderError::new("history failed")));
    hub.poll_open_history();
    assert_eq!(hub.open_history_mark(), Some(HistoryMark::CouldNotLoad));

    hub.retry_open_history();

    assert_eq!(*held.loads.borrow(), vec![ADA.to_string(), ADA.to_string()]);
    assert_eq!(hub.open_history_mark(), Some(HistoryMark::Loading));
}

#[test]
fn opening_a_channel_returns_without_blocking_calls_and_its_load_lands_later() {
    let (mut hub, held) = hub_with_holding_provider();
    hub.set_section(HubSection::Channels);
    let general = "19:general@thread.tacv2";

    hub.open_channel(general).expect("open");

    assert!(
        held.blocking.borrow().is_empty(),
        "{:?}",
        held.blocking.borrow()
    );
    assert_eq!(hub.open_history_mark(), Some(HistoryMark::Loading));
    held.release_load(general, Ok(vec![ChatLine::plain("p-1", "post")]));
    hub.poll_open_history();
    assert_eq!(shown(&hub), vec!["post".to_string()]);
    assert_eq!(hub.open_history_mark(), None);
}

#[test]
fn mark_read_starts_as_an_action_and_its_failure_changes_nothing_the_user_sees() {
    let (mut hub, held) = hub_with_holding_provider();
    hub.open_account_conversation(&org(), ADA).expect("open");
    held.release_load(ADA, Ok(vec![ChatLine::plain("a-1", "from Ada")]));
    hub.poll_open_history();
    let (ticket, action) = held.actions.borrow()[0].clone();
    assert_eq!(
        action,
        ChatAction::MarkRead {
            conversation_id: ADA.into()
        }
    );
    let before = (hub.prepared_stream(), hub.chat_error().map(str::to_string));

    held.finished_actions.borrow_mut().push(FinishedChatAction {
        ticket,
        result: Err(ProviderError::new("consumption horizon refused")),
    });
    hub.poll_chat_actions();

    assert_eq!(
        (hub.prepared_stream(), hub.chat_error().map(str::to_string)),
        before
    );
    assert_eq!(
        crate::controller::chats::take_written_error_log_lines(),
        vec![format!(
            "mark read of {ADA} failed: consumption horizon refused"
        )]
    );
}

#[test]
fn the_loading_mark_could_not_load_and_retry_come_from_the_catalog() {
    let (mut hub, held) = hub_with_holding_provider();
    hub.resolve_interface_language("de");
    hub.open_account_conversation(&org(), ADA).expect("open");
    let loading = hub
        .open_history_mark()
        .map(|mark| hub.chats_history_mark_label(mark));
    held.release_load(ADA, Err(ProviderError::new("history failed")));
    hub.poll_open_history();
    let failed = hub
        .open_history_mark()
        .map(|mark| hub.chats_history_mark_label(mark));

    assert_eq!(
        (loading, failed, hub.chats_history_retry_label()),
        (
            Some("Nachrichten werden geladen…"),
            Some("Nachrichten konnten nicht geladen werden"),
            "Erneut versuchen"
        )
    );
}

/// The unread count the list shows for `conversation_id`.
fn unread_of(hub: &HubController, conversation_id: &str) -> Option<u32> {
    hub.visible_conversations()
        .iter()
        .find(|row| row.id == conversation_id)
        .map(|row| row.unread_count)
}

#[test]
fn a_conversation_whose_load_failed_stays_unread() {
    let (mut hub, held) = hub_with_holding_provider();
    hub.open_account_conversation(&org(), ADA).expect("open");
    held.release_load(ADA, Err(ProviderError::new("history failed")));
    hub.poll_open_history();

    assert_eq!(unread_of(&hub, ADA), Some(2));
}
