//! A **Conversation** somebody new started (hub-upstream-ui-ports 33).

use super::*;
use crate::controller::chats::chat_request::ChatRequestButton;
use std::cell::Cell;
use xbabel_core::{
    ChatAction, ChatActionOutcome, ChatActionTicket, FinishedChatAction, MessageActionSupport,
    ProviderError,
};

const ADA: &str = "19:ada_me@unq.gbl.spaces";

/// What Teams holds: whether Ada waits for an answer, and what the **Hub** started.
struct Teams {
    waits: Cell<bool>,
    started: RefCell<Vec<(ChatActionTicket, ChatAction)>>,
    finished: RefCell<Vec<FinishedChatAction>>,
}

impl Teams {
    fn actions(&self) -> Vec<ChatAction> {
        let started = self.started.borrow();
        started.iter().map(|(_, action)| action.clone()).collect()
    }

    fn answers_last(&self, result: Result<ChatActionOutcome, ProviderError>) {
        let ticket = self.started.borrow().last().expect("started").0;
        if result.is_ok()
            && matches!(
                self.actions().last(),
                Some(ChatAction::AnswerChatRequest { accept: true, .. })
            )
        {
            self.waits.set(false);
        }
        self.finished
            .borrow_mut()
            .push(FinishedChatAction { ticket, result });
    }
}

struct Provider {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
    teams: Rc<Teams>,
    loading: RefCell<Option<String>>,
}

impl ChatProvider for Provider {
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

    fn conversation_is_request(&self, _: &str) -> bool {
        self.teams.waits.get()
    }

    fn message_action_support(&self) -> MessageActionSupport {
        MessageActionSupport::ALL
    }

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(vec![ChatLine::plain("m1", "hello")])
    }

    fn begin_background_latest_messages(&self, conversation_id: &str) -> bool {
        *self.loading.borrow_mut() = Some(conversation_id.to_string());
        true
    }

    fn take_background_latest_messages(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        let id = self.loading.borrow_mut().take()?;
        Some((id, self.latest_messages("")))
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        panic!("a send on the caller")
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        panic!("a mark read on the caller")
    }

    fn begin_chat_action(&mut self, action: ChatAction) -> Option<ChatActionTicket> {
        let ticket = ChatActionTicket::next();
        self.teams.started.borrow_mut().push((ticket, action));
        Some(ticket)
    }

    fn take_finished_chat_actions(&mut self) -> Vec<FinishedChatAction> {
        std::mem::take(&mut *self.teams.finished.borrow_mut())
    }
}

/// The **Hub** with the open **Conversation** of `kind` that waits for an answer.
fn request_of(kind: ConversationKind) -> (HubController, Rc<Teams>) {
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
    let teams = Rc::new(Teams {
        waits: Cell::new(true),
        started: RefCell::default(),
        finished: RefCell::default(),
    });
    let mut chat = direct_summary(&org, ADA, ContextKind::Work, 1);
    chat.kind = kind;
    hub.attach_chat_provider(Box::new(Provider {
        account_id: org,
        conversations: vec![chat],
        teams: Rc::clone(&teams),
        loading: RefCell::default(),
    }));
    hub.refresh_live_inbox();
    hub.open_conversation(ADA).expect("open");
    hub.poll_open_history();
    (hub, teams)
}

fn buttons(hub: &HubController) -> Vec<ChatRequestButton> {
    let line = hub.open_chat_request().expect("line");
    line.buttons.into_iter().map(|(button, _)| button).collect()
}

fn answer(accept: bool) -> ChatAction {
    ChatAction::AnswerChatRequest {
        conversation_id: ADA.into(),
        accept,
    }
}

fn mark_read() -> ChatAction {
    ChatAction::MarkRead {
        conversation_id: ADA.into(),
    }
}

#[test]
fn nothing_the_other_side_sees_goes_out_before_the_yes() {
    let (mut hub, teams) = request_of(ConversationKind::Direct);
    assert_eq!(hub.open_thread().expect("open").lines.len(), 1);

    let refused = hub.submit_open_composer(ADA, "hi").expect_err("refused");
    assert_eq!(refused.message, "Nicht gesendet: Nimm den Chat zuerst an.");
    assert!(hub.send_conversation_text(ADA, "hi").is_err());
    assert!(hub.send_open_reply(ADA, "hi", "m1", "hello").is_err());
    assert!(hub.add_open_reaction(ADA, "m1", "like").is_err());
    // Copying reaches nobody.
    let offered = hub.open_message_actions("m1");
    assert!(
        offered
            .iter()
            .all(|action| action.kind == MessageActionKind::Copy)
    );
    assert!(!hub.offers_voice_message());

    // No read receipt either, and the message is not kept as «not sent».
    assert_eq!(teams.actions(), []);
    assert_eq!(hub.open_thread().expect("open").lines.len(), 1);
    // The messages can be read on.
    assert!(hub.older_messages_label().is_some());
    hub.load_older_open_lines().expect("older");
    assert_eq!(teams.actions().len(), 1);
}

#[test]
fn the_yes_reaches_teams_and_then_the_conversation_is_like_any_other() {
    let (mut hub, teams) = request_of(ConversationKind::Direct);
    assert_eq!(
        buttons(&hub),
        [ChatRequestButton::Accept, ChatRequestButton::Block]
    );
    hub.press_chat_request_button(ChatRequestButton::Accept);
    assert_eq!(teams.actions(), [answer(true)]);
    // On its way: no second answer.
    assert!(buttons(&hub).is_empty());
    hub.press_chat_request_button(ChatRequestButton::Accept);
    assert_eq!(teams.actions().len(), 1);

    teams.answers_last(Ok(ChatActionOutcome::Done));
    hub.poll_chat_actions();
    assert_eq!(hub.open_chat_request(), None);
    assert_eq!(teams.actions(), [answer(true), mark_read()]);
    hub.submit_open_composer(ADA, "hi").expect("sends");
}

#[test]
fn blocking_asks_once_before_it_is_done() {
    let (mut hub, teams) = request_of(ConversationKind::Direct);
    // The confirmation counts only after the question.
    hub.press_chat_request_button(ChatRequestButton::ReallyBlock);
    hub.press_chat_request_button(ChatRequestButton::Block);
    assert_eq!(
        buttons(&hub),
        [ChatRequestButton::ReallyBlock, ChatRequestButton::KeepOpen]
    );
    hub.press_chat_request_button(ChatRequestButton::KeepOpen);
    assert_eq!(teams.actions(), []);

    hub.press_chat_request_button(ChatRequestButton::Block);
    hub.press_chat_request_button(ChatRequestButton::ReallyBlock);
    assert_eq!(teams.actions(), [answer(false)]);
    teams.answers_last(Ok(ChatActionOutcome::Done));
    hub.poll_chat_actions();
    let line = hub.open_chat_request().expect("line");
    assert_eq!(line.text, "Du hast diese Person blockiert.");
    assert!(line.buttons.is_empty());
    assert!(hub.submit_open_composer(ADA, "hi").is_err());
}

#[test]
fn a_refusal_of_teams_stays_on_the_line() {
    let (mut hub, teams) = request_of(ConversationKind::Direct);
    for press in [
        &[ChatRequestButton::Accept][..],
        &[ChatRequestButton::Block, ChatRequestButton::ReallyBlock],
    ] {
        for button in press {
            hub.press_chat_request_button(*button);
        }
        teams.answers_last(Err(ProviderError::new("HTTP 403")));
        hub.poll_chat_actions();
        let line = hub.open_chat_request().expect("line");
        assert_eq!(line.text, "Teams hat das nicht angenommen: HTTP 403");
        assert_eq!(
            buttons(&hub),
            [ChatRequestButton::Accept, ChatRequestButton::Block]
        );
    }
    assert!(!teams.actions().contains(&mark_read()));
}

#[test]
fn a_group_can_be_accepted_and_names_nobody_to_block() {
    let (hub, _) = request_of(ConversationKind::Group);
    assert_eq!(buttons(&hub), [ChatRequestButton::Accept]);
}
