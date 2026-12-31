//! A send from the **Hub** goes through the chat action pair (ADR-0038) and shows at once as a
//! **PendingMessage** (network-off-the-chat-mutations 01).

use super::*;
use crate::controller::call_transcript::fixture::InCall;
use crate::controller::chats::PendingMark;
use std::cell::Cell;
use xbabel_core::{
    ChatAction, ChatActionOutcome, ChatActionTicket, FinishedChatAction, ProviderError, SendAttempt,
};

const ADA: &str = "19:ada_me@unq.gbl.spaces";

/// What the test sees of a holding fake: the started actions and the blocking sends.
#[derive(Default)]
struct Held {
    started: RefCell<Vec<(ChatActionTicket, ChatAction)>>,
    /// The try each started send was.
    attempts: RefCell<Vec<SendAttempt>>,
    finished: RefCell<Vec<FinishedChatAction>>,
    blocking_sends: Cell<u32>,
    /// What a later history read answers in place of the first lines.
    later_history: RefCell<Option<Vec<ChatLine>>>,
}

impl Held {
    fn started_texts(&self) -> Vec<String> {
        self.started
            .borrow()
            .iter()
            .filter_map(|(_, action)| match action {
                ChatAction::SendText { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    /// The ticket of the latest started send of `text`.
    fn ticket_of(&self, text: &str) -> ChatActionTicket {
        self.started
            .borrow()
            .iter()
            .rev()
            .find(|(_, action)| matches!(action, ChatAction::SendText { text: sent, .. } if sent == text))
            .map(|(ticket, _)| *ticket)
            .expect("send started")
    }

    /// The **Provider** accepted `text` under `message_id`.
    fn confirm(&self, text: &str, message_id: &str) {
        let ticket = self.ticket_of(text);
        self.finished.borrow_mut().push(FinishedChatAction {
            ticket,
            result: Ok(ChatActionOutcome::Sent {
                message_id: message_id.into(),
            }),
        });
    }

    /// The **Provider** refused `text`.
    fn refuse(&self, text: &str, reason: &str) {
        let ticket = self.ticket_of(text);
        self.finished.borrow_mut().push(FinishedChatAction {
            ticket,
            result: Err(ProviderError::new(reason)),
        });
    }
}

/// A **ChatProvider** that holds every started action until the test releases it.
struct HoldingSends {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
    lines: Vec<ChatLine>,
    held: Rc<Held>,
    /// The started background load, answered with `lines` on the next take.
    loading: RefCell<Option<String>>,
}

impl ChatProvider for HoldingSends {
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
        Ok(self.lines.clone())
    }

    fn begin_background_latest_messages(&self, conversation_id: &str) -> bool {
        *self.loading.borrow_mut() = Some(conversation_id.to_string());
        true
    }

    fn take_background_latest_messages(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        let id = self.loading.borrow_mut().take()?;
        let later = self.held.later_history.borrow().clone();
        Some((id, Ok(later.unwrap_or_else(|| self.lines.clone()))))
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        self.held
            .blocking_sends
            .set(self.held.blocking_sends.get() + 1);
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn begin_chat_action(&mut self, action: ChatAction) -> Option<ChatActionTicket> {
        let mut started = self.held.started.borrow_mut();
        let ticket = ChatActionTicket::next();
        started.push((ticket, action));
        Some(ticket)
    }

    fn begin_send(
        &mut self,
        action: ChatAction,
        attempt: &SendAttempt,
    ) -> Option<ChatActionTicket> {
        self.held.attempts.borrow_mut().push(attempt.clone());
        self.begin_chat_action(action)
    }

    fn take_finished_chat_actions(&mut self) -> Vec<FinishedChatAction> {
        std::mem::take(&mut *self.held.finished.borrow_mut())
    }
}

/// A **Hub** with the Teams Org **Conversation** with Ada open; sends are held by the fake.
fn hub_with_open_ada(lines: Vec<ChatLine>) -> (HubController, Rc<Held>) {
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
    hub.attach_chat_provider(Box::new(HoldingSends {
        account_id: org.clone(),
        conversations: vec![direct_summary(&org, ADA, ContextKind::Work, 0)],
        lines,
        held: Rc::clone(&held),
        loading: RefCell::default(),
    }));
    hub.refresh_live_inbox();
    hub.open_conversation(ADA).expect("open");
    hub.poll_open_history();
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
fn enter_returns_without_the_blocking_send_and_shows_the_message_as_sending() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());

    hub.send_open_text(ADA, "ping").expect("send starts");

    assert_eq!(held.blocking_sends.get(), 0);
    assert_eq!(held.started_texts(), vec!["ping".to_string()]);
    assert_eq!(
        shown(&hub),
        vec![("ping".to_string(), Some(PendingMark::Sending))]
    );
}

#[test]
fn a_confirmed_send_becomes_the_providers_line_under_the_server_id() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    hub.send_open_text(ADA, "ping").expect("send starts");

    held.confirm("ping", "1700000000001");
    hub.poll_chat_actions();

    let thread = hub.open_thread().expect("open");
    assert_eq!(thread.lines.len(), 1);
    assert_eq!(thread.lines[0].id, "1700000000001");
    assert_eq!(shown(&hub), vec![("ping".to_string(), None)]);
}

#[test]
fn a_refused_send_stays_marked_not_sent_with_its_text() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    hub.send_open_text(ADA, "ping").expect("send starts");

    held.refuse("ping", "post failed");
    hub.poll_chat_actions();

    assert_eq!(
        shown(&hub),
        vec![("ping".to_string(), Some(PendingMark::NotSent))]
    );
}

#[test]
fn quick_sends_start_in_order_each_after_the_one_before_finished() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    for text in ["one", "two", "three"] {
        hub.send_open_text(ADA, text).expect("send starts");
    }
    assert_eq!(held.started_texts(), vec!["one".to_string()]);

    held.confirm("one", "m-1");
    hub.poll_chat_actions();
    assert_eq!(
        held.started_texts(),
        vec!["one".to_string(), "two".to_string()]
    );

    held.confirm("two", "m-2");
    hub.poll_chat_actions();
    assert_eq!(
        held.started_texts(),
        vec!["one".to_string(), "two".to_string(), "three".to_string()]
    );
}

#[test]
fn a_refused_first_send_still_lets_the_second_and_third_go_out() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    for text in ["one", "two", "three"] {
        hub.send_open_text(ADA, text).expect("send starts");
    }

    held.refuse("one", "post failed");
    hub.poll_chat_actions();
    held.confirm("two", "m-2");
    hub.poll_chat_actions();
    held.confirm("three", "m-3");
    hub.poll_chat_actions();

    assert_eq!(
        shown(&hub),
        vec![
            ("one".to_string(), Some(PendingMark::NotSent)),
            ("two".to_string(), None),
            ("three".to_string(), None),
        ]
    );
}

/// The user's own message as the Teams Org live connection delivers it.
fn live_own_copy(hub: &mut HubController, message_id: &str, body: &str) {
    use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};
    hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
        account_id: AccountId("teams-org".into()),
        event: MessageEvent {
            resource_type: "NewMessage".into(),
            kind: EventKind::NewMessage,
            conversation_id: Some(ADA.into()),
            message_id: Some(message_id.into()),
            received_at: chrono::DateTime::from_timestamp(1_700_000_009, 0).expect("time"),
        },
        line: Some(ChatLine::plain(message_id, body).with_from_self(true)),
    });
}

#[test]
fn an_early_live_copy_takes_the_oldest_sending_line_and_one_line_remains() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    hub.send_open_text(ADA, "ping").expect("send starts");
    hub.send_open_text(ADA, "ping").expect("second send waits");

    live_own_copy(&mut hub, "m-1", "ping");
    held.confirm("ping", "m-1");
    hub.poll_chat_actions();

    let ids: Vec<String> = hub
        .open_thread()
        .expect("open")
        .lines
        .iter()
        .map(|line| line.id.clone())
        .collect();
    assert_eq!(ids.len(), 2);
    assert_eq!(ids[0], "m-1");
    assert_eq!(
        shown(&hub),
        vec![
            ("ping".to_string(), None),
            ("ping".to_string(), Some(PendingMark::Sending)),
        ]
    );
}

/// Teams answers with HTML, which reads back with at most one empty line and no doubled space.
#[test]
fn a_live_copy_of_a_message_on_several_lines_takes_its_sending_line() {
    let (mut hub, _held) = hub_with_open_ada(Vec::new());
    hub.send_open_text(ADA, "Milk\n\n\nBread  now")
        .expect("send starts");

    live_own_copy(&mut hub, "m-1", "Milk\n\nBread now");

    assert_eq!(shown(&hub), vec![("Milk\n\nBread now".to_string(), None)]);
}

#[test]
fn a_message_on_several_lines_shows_once_after_the_history_is_read_again() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    hub.send_open_text(ADA, "Milk\nBread").expect("send starts");
    let once = vec![("Milk\nBread".to_string(), None)];
    held.confirm("Milk\nBread", "m-1");
    hub.poll_chat_actions();
    assert_eq!(shown(&hub), once);

    *held.later_history.borrow_mut() = Some(vec![
        ChatLine::plain("m-1", "Milk\nBread").with_from_self(true),
    ]);
    hub.open_conversation(ADA).expect("read again");
    hub.poll_open_history();

    assert_eq!(shown(&hub), once);
}

#[test]
fn a_live_copy_matches_no_body_once_nothing_is_sending() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    hub.send_open_text(ADA, "ping").expect("send starts");
    held.refuse("ping", "post failed");
    hub.poll_chat_actions();

    live_own_copy(&mut hub, "m-9", "ping");

    assert_eq!(
        shown(&hub),
        vec![
            ("ping".to_string(), Some(PendingMark::NotSent)),
            ("ping".to_string(), None),
        ]
    );
}

#[test]
fn after_a_reload_a_new_send_never_takes_the_id_of_an_earlier_line() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    hub.send_open_text(ADA, "one").expect("send starts");
    held.refuse("one", "post failed");
    hub.poll_chat_actions();
    let earlier = hub.open_thread().expect("open").lines[0].id.clone();

    hub.open_conversation(ADA).expect("reload");
    hub.send_open_text(ADA, "two").expect("send starts");

    let thread = hub.open_thread().expect("open");
    let two = thread
        .lines
        .iter()
        .find(|line| line.body == "two")
        .expect("two shows");
    assert_ne!(two.id, earlier);
}

#[test]
fn enter_and_the_send_buttons_send_no_stopped_typing() {
    let main = include_str!("../../../main.rs");
    let composer = main
        .split("let _chat_draft_sub")
        .nth(1)
        .and_then(|rest| rest.split("let directory_search_input").next())
        .expect("both composers");
    let thread = include_str!("../../../ui_calendar/chat_thread.rs");
    let call_chat = include_str!("../../../ui_call_cockpit/widgets.rs");

    assert!(!composer.contains("set_open_typing"));
    assert!(!thread.contains("set_open_typing"));
    assert!(!call_chat.contains("set_open_typing"));
}

#[test]
fn the_sending_and_not_sent_marks_come_from_the_catalog_and_paint_on_the_line() {
    let (mut hub, _held) = hub_with_open_ada(Vec::new());
    hub.resolve_interface_language("de");
    let german = [
        hub.chats_pending_mark_label(PendingMark::Sending),
        hub.chats_pending_mark_label(PendingMark::NotSent),
    ];
    hub.resolve_interface_language("en");
    let english = [
        hub.chats_pending_mark_label(PendingMark::Sending),
        hub.chats_pending_mark_label(PendingMark::NotSent),
    ];
    let thread = include_str!("../../../ui_calendar/chat_thread.rs");

    assert_eq!(german, ["Wird gesendet…", "Nicht gesendet"]);
    assert_eq!(english, ["Sending…", "Not sent"]);
    assert!(thread.contains("chats_pending_mark_label(mark)"));
    assert!(thread.contains("item.pending"));
}

/// A one-to-one **Call** with Ada whose chat **Provider** holds every send.
fn call_with_holding_chat() -> (InCall, Rc<Held>) {
    use crate::controller::call_transcript::fixture::{one_to_one, ungated, work};
    let mut call = one_to_one(ungated());
    let held = Rc::new(Held::default());
    let account_id = work();
    call.hub.attach_chat_provider(Box::new(HoldingSends {
        conversations: vec![direct_summary(&account_id, ADA, ContextKind::Work, 0)],
        account_id,
        lines: Vec::new(),
        held: Rc::clone(&held),
        loading: RefCell::default(),
    }));
    (call, held)
}

#[test]
fn the_chat_of_a_running_call_sends_through_the_action_pair() {
    let (mut call, held) = call_with_holding_chat();

    call.hub
        .send_call_chat_text("hello in call")
        .expect("send starts");

    assert_eq!(held.blocking_sends.get(), 0);
    assert_eq!(held.started_texts(), vec!["hello in call".to_string()]);
}

#[test]
fn the_transcript_consent_request_sends_through_the_action_pair() {
    let (mut call, held) = call_with_holding_chat();
    call.hub.start_whole_call_transcript();

    call.hub
        .send_transcript_consent_request()
        .expect("send starts");

    assert_eq!(held.blocking_sends.get(), 0);
    assert_eq!(held.started_texts().len(), 1);
}

#[test]
fn the_tick_takes_finished_chat_actions() {
    let tick = include_str!("../../../hub_tick.rs");
    assert!(tick.contains("self.hub.poll_chat_actions()"));
}

/// The local id of the line the open **Conversation** shows with `body`.
fn line_id_of(hub: &HubController, body: &str) -> String {
    hub.open_thread()
        .expect("open")
        .lines
        .iter()
        .find(|line| line.body == body)
        .map(|line| line.id.clone())
        .expect("line shows")
}

#[test]
fn retry_on_a_not_sent_line_marks_it_sending_and_starts_one_new_send() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    hub.send_open_text(ADA, "ping").expect("send starts");
    held.refuse("ping", "post failed");
    hub.poll_chat_actions();

    hub.retry_pending_message(&line_id_of(&hub, "ping"));

    assert_eq!(
        held.started_texts(),
        vec!["ping".to_string(), "ping".to_string()]
    );
    assert_eq!(
        shown(&hub),
        vec![("ping".to_string(), Some(PendingMark::Sending))]
    );
}

#[test]
fn a_retried_send_the_provider_accepts_becomes_the_confirmed_line() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    hub.send_open_text(ADA, "ping").expect("send starts");
    held.refuse("ping", "post failed");
    hub.poll_chat_actions();
    hub.retry_pending_message(&line_id_of(&hub, "ping"));

    held.confirm("ping", "m-7");
    hub.poll_chat_actions();

    assert_eq!(line_id_of(&hub, "ping"), "m-7");
    assert_eq!(shown(&hub), vec![("ping".to_string(), None)]);
}

#[test]
fn a_retry_names_the_message_of_the_first_try() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    for text in ["ping", "pong"] {
        hub.send_open_text(ADA, text).expect("send starts");
        held.refuse(text, "no answer");
        hub.poll_chat_actions();
    }
    hub.retry_pending_message(&line_id_of(&hub, "ping"));
    held.refuse("ping", "no answer");
    hub.poll_chat_actions();
    hub.retry_pending_message(&line_id_of(&hub, "ping"));

    let attempts = held.attempts.borrow();
    let [ping, pong, second, third] = &attempts[..] else {
        panic!("{attempts:?}");
    };
    assert!(!ping.is_retry() && !pong.is_retry());
    assert_ne!(ping.message_id(), pong.message_id());
    assert_eq!((second, third), (&ping.again(), &ping.again()));
}

/// The first try arrived, so the live copy stands beside the line marked as not sent.
#[test]
fn a_retry_that_finds_its_message_leaves_one_line_without_a_mark() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    hub.send_open_text(ADA, "ping").expect("send starts");
    held.refuse("ping", "no answer");
    hub.poll_chat_actions();
    let copy = ChatLine::plain("m-7", "ping").with_from_self(true);
    hub.deliver_chat_line(&AccountId("teams-org".into()), ADA, copy);

    let pending = |hub: &HubController| {
        let lines = hub.open_thread().expect("open").lines.clone();
        lines
            .into_iter()
            .map(|line| line.id)
            .find(|id| hub.pending_message_offers_retry(id))
    };
    hub.retry_pending_message(&pending(&hub).expect("not sent"));
    held.confirm("ping", "m-7");
    hub.poll_chat_actions();

    assert_eq!(shown(&hub), vec![("ping".to_string(), None)]);
    assert_eq!(line_id_of(&hub, "ping"), "m-7");
}

#[test]
fn a_retried_send_goes_out_behind_the_sends_already_queued() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    for text in ["one", "two", "three"] {
        hub.send_open_text(ADA, text).expect("send starts");
    }
    held.refuse("one", "post failed");
    hub.poll_chat_actions();

    hub.retry_pending_message(&line_id_of(&hub, "one"));
    held.confirm("two", "m-2");
    hub.poll_chat_actions();
    held.confirm("three", "m-3");
    hub.poll_chat_actions();

    assert_eq!(
        held.started_texts(),
        ["one", "two", "three", "one"].map(String::from)
    );
}

#[test]
fn a_retried_send_the_provider_refuses_again_is_marked_not_sent_again() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    hub.send_open_text(ADA, "ping").expect("send starts");
    held.refuse("ping", "post failed");
    hub.poll_chat_actions();
    hub.retry_pending_message(&line_id_of(&hub, "ping"));

    held.refuse("ping", "post failed again");
    hub.poll_chat_actions();

    assert_eq!(
        shown(&hub),
        vec![("ping".to_string(), Some(PendingMark::NotSent))]
    );
}

#[test]
fn discard_removes_the_not_sent_line_and_leaves_the_others() {
    let (mut hub, held) = hub_with_open_ada(vec![ChatLine::plain("m-0", "hi Ada")]);
    hub.send_open_text(ADA, "one").expect("send starts");
    hub.send_open_text(ADA, "two").expect("send waits");
    held.refuse("one", "post failed");
    hub.poll_chat_actions();

    hub.discard_pending_message(&line_id_of(&hub, "one"));

    assert_eq!(
        shown(&hub),
        vec![
            ("hi Ada".to_string(), None),
            ("two".to_string(), Some(PendingMark::Sending)),
        ]
    );
}

#[test]
fn retry_and_discard_are_offered_only_on_a_not_sent_line() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    for text in ["confirmed", "refused", "sending"] {
        hub.send_open_text(ADA, text).expect("send starts");
    }
    held.confirm("confirmed", "m-1");
    hub.poll_chat_actions();
    held.refuse("refused", "post failed");
    hub.poll_chat_actions();

    let offered = ["confirmed", "refused", "sending"]
        .map(|body| hub.pending_message_offers_retry(&line_id_of(&hub, body)));

    assert_eq!(offered, [false, true, false]);
}

#[test]
fn retry_and_discard_leave_a_sending_line_alone() {
    let (mut hub, held) = hub_with_open_ada(Vec::new());
    hub.send_open_text(ADA, "ping").expect("send starts");
    let ping = line_id_of(&hub, "ping");

    hub.retry_pending_message(&ping);
    hub.discard_pending_message(&ping);

    assert_eq!(held.started_texts(), vec!["ping".to_string()]);
    assert_eq!(
        shown(&hub),
        vec![("ping".to_string(), Some(PendingMark::Sending))]
    );
}

#[test]
fn the_retry_and_discard_controls_take_their_labels_from_the_catalog_and_call_the_hub() {
    let (mut hub, _held) = hub_with_open_ada(Vec::new());
    hub.resolve_interface_language("de");
    let german = [
        hub.chats_pending_retry_label(),
        hub.chats_pending_discard_label(),
    ];
    hub.resolve_interface_language("en");
    let english = [
        hub.chats_pending_retry_label(),
        hub.chats_pending_discard_label(),
    ];

    assert_eq!(german, ["Erneut senden", "Verwerfen"]);
    assert_eq!(english, ["Send again", "Discard"]);
    for shell in [
        include_str!("../../../ui_calendar/chat_thread.rs"),
        include_str!("../../../ui_call_cockpit/widgets.rs"),
    ] {
        assert!(shell.contains("pending_message_offers_retry("));
        assert!(shell.contains(".retry_pending_message("));
        assert!(shell.contains(".discard_pending_message("));
        assert!(shell.contains("chats_pending_retry_label()"));
        assert!(shell.contains("chats_pending_discard_label()"));
    }
}
