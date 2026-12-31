use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use crate::controller::tests::instant_pair::InstantPair;
use xbabel_core::{
    ChatProvider, ContextKind, ConversationKind, ConversationSummary, MessageActionSupport,
};
use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};

const ADA: &str = "19:ada_me@unq.gbl.spaces";
const BOB: &str = "19:bob_me@unq.gbl.spaces";

type Log = Rc<RefCell<Vec<String>>>;

/// An edit with these words is refused as the Org **Provider** refuses one.
const REFUSED: &str = "too much to lose";

struct ActingChat {
    account_id: AccountId,
    lines: Rc<RefCell<Vec<ChatLine>>>,
    log: Log,
    /// The first page (read on open) has nothing older; a later page does.
    older_asked: std::cell::Cell<bool>,
    /// What the real **Provider** of the **Account**'s kind declares.
    support: MessageActionSupport,
}

impl ChatProvider for ActingChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn message_action_support(&self) -> MessageActionSupport {
        self.support
    }
    fn session_health(&self) -> xbabel_core::SessionHealth {
        xbabel_core::SessionHealth::Connected
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok([(ADA, "Ada"), (BOB, "Bob")]
            .map(|(id, title)| ConversationSummary {
                id: id.into(),
                account_id: self.account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: title.into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .to_vec())
    }
    fn has_conversation_list(&self) -> bool {
        true
    }
    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(self.lines.borrow().clone())
    }
    fn older_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        if !self.older_asked.replace(true) {
            return Ok(Vec::new());
        }
        Ok(vec![ChatLine::plain("0900", "from before")])
    }
    fn send_text(&mut self, _: &str, text: &str) -> Result<(), ProviderError> {
        self.log.borrow_mut().push(format!("send:{text}"));
        Ok(())
    }
    fn send_reply(
        &mut self,
        _: &str,
        text: &str,
        quoted_message_id: &str,
        quoted_preview: &str,
    ) -> Result<(), ProviderError> {
        self.log
            .borrow_mut()
            .push(format!("reply:{quoted_message_id}:{quoted_preview}:{text}"));
        Ok(())
    }
    fn edit_message(&mut self, _: &str, message_id: &str, text: &str) -> Result<(), ProviderError> {
        self.log
            .borrow_mut()
            .push(format!("edit:{message_id}:{text}"));
        if text == REFUSED {
            let refusal = xbabel_teams::org_chat::EDIT_WOULD_LOSE_CONTENT;
            return Err(ProviderError::new(refusal));
        }
        Ok(())
    }
    fn soft_delete_message(&mut self, _: &str, message_id: &str) -> Result<(), ProviderError> {
        self.log.borrow_mut().push(format!("delete:{message_id}"));
        Ok(())
    }
    fn undo_delete_message(&mut self, _: &str, message_id: &str) -> Result<(), ProviderError> {
        self.log.borrow_mut().push(format!("undo:{message_id}"));
        Ok(())
    }
    fn add_reaction(&mut self, _: &str, message_id: &str, key: &str) -> Result<(), ProviderError> {
        self.log
            .borrow_mut()
            .push(format!("react:{message_id}:{key}"));
        Ok(())
    }
    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

/// The declaration of the real chat **Provider** behind each kind of **Account**.
fn declared_support(provider: &ProviderKind) -> MessageActionSupport {
    let id = AccountId("declared".into());
    match provider {
        ProviderKind::TeamsOrg => {
            xbabel_teams::org_chat::TeamsOrgLibraryChat::connected(id, Vec::new())
                .message_action_support()
        }
        ProviderKind::TeamsPersonal => {
            xbabel_teams::personal_chat::TeamsPersonalLibraryChat::connected(id, Vec::new())
                .message_action_support()
        }
        ProviderKind::Slack => {
            xbabel_slack::SlackHttpChatProvider::new(id, "xoxp-test".into(), "http://127.0.0.1:9")
                .message_action_support()
        }
        ProviderKind::Matrix => {
            xbabel_matrix::FakeMatrixChatProvider::new(id).message_action_support()
        }
        ProviderKind::NextcloudTalk => {
            xbabel_talk::FakeTalkChatProvider::new(id).message_action_support()
        }
        // An IPC plugin does not override the default.
        _ => MessageActionSupport::default(),
    }
}

fn own(id: &str, body: &str) -> ChatLine {
    ChatLine {
        from_self: true,
        ..ChatLine::plain(id, body)
    }
}

fn theirs(id: &str, body: &str) -> ChatLine {
    ChatLine {
        sender_name: Some("Ada".into()),
        ..ChatLine::plain(id, body)
    }
}

fn hub_on(provider: ProviderKind, lines: Vec<ChatLine>) -> (HubController, Log) {
    let org = AccountId("teams-org".into());
    let support = declared_support(&provider);
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let log = Log::default();
    let fake = ActingChat {
        account_id: org,
        lines: Rc::new(RefCell::new(lines)),
        log: Rc::clone(&log),
        older_asked: std::cell::Cell::new(false),
        support,
    };
    hub.attach_chat_provider(Box::new(InstantPair::new(fake)));
    hub.refresh_live_inbox();
    hub.open_conversation(ADA).expect("open");
    hub.settle_open_history();
    log.borrow_mut().clear();
    (hub, log)
}

fn kinds(actions: &[MessageAction]) -> Vec<MessageActionKind> {
    actions.iter().map(|action| action.kind).collect()
}

#[test]
fn own_messages_offer_edit_and_delete_others_only_reply_and_reactions() {
    let (hub, _) = hub_on(
        ProviderKind::TeamsOrg,
        vec![theirs("1000", "hi"), own("1001", "hello")],
    );
    let reactions = [
        MessageActionKind::React("like"),
        MessageActionKind::React("heart"),
        MessageActionKind::React("laugh"),
    ];
    let mut on_own = vec![
        MessageActionKind::Reply,
        MessageActionKind::Edit,
        MessageActionKind::Delete,
        MessageActionKind::Copy,
        MessageActionKind::Remind,
    ];
    on_own.extend(reactions);
    let mut on_theirs = vec![
        MessageActionKind::Reply,
        MessageActionKind::Copy,
        MessageActionKind::Remind,
    ];
    on_theirs.extend(reactions);
    assert_eq!(kinds(&hub.open_message_actions("1001")), on_own);
    assert_eq!(kinds(&hub.open_message_actions("1000")), on_theirs);
    let labels: Vec<String> = hub
        .open_message_actions("1001")
        .into_iter()
        .map(|action| action.label)
        .collect();
    assert_eq!(
        labels,
        [
            "Antworten",
            "Bearbeiten",
            "Löschen",
            "Text kopieren",
            "Erinnern",
            "👍",
            "❤️",
            "😂"
        ]
    );
    assert_eq!(hub.older_messages_label(), Some("Ältere Nachrichten laden"));
}

#[test]
fn a_deleted_message_offers_nothing() {
    let deleted = ChatLine {
        deleted: true,
        ..own("1001", "gone")
    };
    let (hub, _) = hub_on(ProviderKind::TeamsOrg, vec![deleted]);
    assert!(hub.open_message_actions("1001").is_empty());
}

#[test]
fn teams_personal_offers_the_same_actions_as_teams_org_but_no_reminder() {
    let lines = || vec![theirs("1000", "hi"), own("1001", "hello")];
    let (org, _) = hub_on(ProviderKind::TeamsOrg, lines());
    let (personal, _) = hub_on(ProviderKind::TeamsPersonal, lines());
    for id in ["1000", "1001"] {
        assert!(!personal.open_message_actions(id).is_empty());
        let mut on_org = org.open_message_actions(id);
        on_org.retain(|action| action.kind != MessageActionKind::Remind);
        assert_eq!(personal.open_message_actions(id), on_org);
    }
    assert_eq!(
        personal.older_messages_label(),
        Some("Ältere Nachrichten laden")
    );
}

#[test]
fn matrix_talk_and_plugin_messages_offer_only_the_copy() {
    for provider in [
        ProviderKind::Matrix,
        ProviderKind::NextcloudTalk,
        ProviderKind::ExternalPlugin("notes".into()),
    ] {
        let (hub, _) = hub_on(provider, vec![own("1001", "hello")]);
        assert_eq!(
            kinds(&hub.open_message_actions("1001")),
            [MessageActionKind::Copy]
        );
        assert_eq!(hub.older_messages_label(), None);
    }
}

#[test]
fn slack_offers_no_older_messages() {
    let (slack, _) = hub_on(ProviderKind::Slack, vec![own("1001", "hello")]);
    assert_eq!(slack.older_messages_label(), None);
}

#[test]
fn selecting_a_message_twice_clears_the_selection() {
    let (mut hub, _) = hub_on(ProviderKind::TeamsOrg, vec![own("1001", "hello")]);
    hub.select_open_message("1001");
    assert_eq!(hub.selected_open_message(), Some("1001"));
    hub.select_open_message("1001");
    assert_eq!(hub.selected_open_message(), None);
}

#[test]
fn a_reaction_reaches_the_provider_with_its_teams_key() {
    let (mut hub, log) = hub_on(ProviderKind::TeamsOrg, vec![theirs("1000", "hi")]);
    hub.run_open_message_action("1000", MessageActionKind::React("heart"))
        .expect("react");
    hub.settle_open_history();
    assert_eq!(*log.borrow(), ["react:1000:heart"]);
}

#[test]
fn edit_fills_the_composer_and_enter_saves_the_edit() {
    let (mut hub, log) = hub_on(ProviderKind::TeamsOrg, vec![own("1001", "helo")]);

    let prefill = hub
        .run_open_message_action("1001", MessageActionKind::Edit)
        .expect("edit");
    assert_eq!(prefill.as_deref(), Some("helo"));
    assert_eq!(
        hub.open_composer_bar(),
        Some(StreamBar {
            text: "Nachricht bearbeiten".into(),
            button: "Abbrechen",
        })
    );

    hub.submit_open_composer(ADA, "hello").expect("save");
    hub.settle_open_history();
    assert_eq!(*log.borrow(), ["edit:1001:hello"]);
    assert_eq!(hub.open_composer_bar(), None, "the edit mode ends");

    hub.submit_open_composer(ADA, "next").expect("plain send");
    hub.settle_open_history();
    assert_eq!(log.borrow().last().map(String::as_str), Some("send:next"));
}

#[test]
fn cancel_leaves_edit_mode_without_touching_the_message() {
    let (mut hub, log) = hub_on(ProviderKind::TeamsOrg, vec![own("1001", "helo")]);
    hub.run_open_message_action("1001", MessageActionKind::Edit)
        .expect("edit");
    hub.cancel_composer_mode();
    hub.submit_open_composer(ADA, "new").expect("send");
    hub.settle_open_history();
    assert_eq!(*log.borrow(), ["send:new"]);
}

#[test]
fn delete_shows_undo_and_undo_restores() {
    let (mut hub, log) = hub_on(ProviderKind::TeamsOrg, vec![own("1001", "oops")]);
    hub.run_open_message_action("1001", MessageActionKind::Delete)
        .expect("delete");
    hub.settle_open_history();
    assert_eq!(
        hub.open_undo_delete_bar(),
        Some(StreamBar {
            text: "Nachricht gelöscht".into(),
            button: "Rückgängig",
        })
    );

    hub.undo_open_delete().expect("undo");
    hub.settle_open_history();
    assert_eq!(*log.borrow(), ["delete:1001", "undo:1001"]);
    assert_eq!(hub.open_undo_delete_bar(), None);
}

#[test]
fn reply_quotes_the_message_and_enter_sends_a_reply() {
    let long = "x".repeat(100);
    let (mut hub, log) = hub_on(ProviderKind::TeamsOrg, vec![theirs("1000", &long)]);
    hub.interface_language = InterfaceLanguage::English;

    hub.run_open_message_action("1000", MessageActionKind::Reply)
        .expect("reply");
    let bar = hub.open_composer_bar().expect("reply bar");
    assert_eq!(bar.text, format!("Reply to Ada: {}", "x".repeat(80)));
    assert_eq!(bar.button, "Cancel");

    hub.submit_open_composer(ADA, "agreed").expect("send reply");
    hub.settle_open_history();
    assert_eq!(
        *log.borrow(),
        [format!("reply:1000:{}:agreed", "x".repeat(80))]
    );
}

#[test]
fn older_messages_come_before_the_shown_ones() {
    let (mut hub, log) = hub_on(ProviderKind::TeamsOrg, vec![theirs("1000", "hi")]);
    hub.interface_language = InterfaceLanguage::English;
    assert_eq!(hub.older_messages_label(), Some("Load older messages"));

    let shown = hub.open_thread().expect("open").lines.len();
    hub.load_older_open_lines().expect("older");
    hub.settle_open_history();
    assert!(log.borrow().is_empty(), "loading sends nothing");
    let ids: Vec<&str> = hub
        .open_thread()
        .expect("open")
        .lines
        .iter()
        .map(|line| line.id.as_str())
        .collect();
    assert_eq!(ids.first(), Some(&"0900"));
    assert_eq!(ids.len(), shown + 1);
}

#[test]
fn prepared_messages_carry_their_id() {
    let (hub, _) = hub_on(ProviderKind::TeamsOrg, vec![own("1001", "hello")]);
    let stream = hub.prepared_stream().expect("stream");
    assert!(stream.messages.iter().any(|message| message.id == "1001"));
}

#[test]
fn the_stream_draws_the_actions_and_both_send_paths_use_the_composer_mode() {
    let thread = include_str!("../../ui_calendar/chat_thread.rs");
    let bars = include_str!("../../ui_calendar/message_actions.rs");
    let shell = include_str!("../../main.rs");
    assert!(thread.contains("submit_open_composer("));
    assert!(shell.contains("submit_open_composer("));
    assert!(!thread.contains("send_open_text("));
    assert!(!shell.contains("send_open_text("));
    for call in [
        "select_open_message(",
        "open_message_actions(",
        "run_open_message_action(",
        "open_message_copy_text(",
        "open_composer_bar()",
        "cancel_composer_mode()",
        "open_undo_delete_bar()",
        "undo_open_delete()",
        "older_messages_label()",
        "load_older_open_lines()",
    ] {
        assert!(bars.contains(call), "{call}");
    }
}

#[test]
fn a_sent_line_the_provider_has_not_confirmed_offers_nothing() {
    for provider in [ProviderKind::TeamsOrg, ProviderKind::Slack] {
        let (mut hub, _) = hub_on(provider, vec![theirs("1000", "hi")]);
        hub.send_conversation_text(ADA, "pong").expect("send");
        let local = hub.open_thread().expect("open").lines.last().expect("line");
        let local = local.id.clone();
        assert_eq!(hub.pending_mark(&local), Some(PendingMark::Sending));
        assert!(hub.open_message_actions(&local).is_empty());

        // Delivered, but the **Provider** named no id: the line still carries the local one.
        hub.poll_chat_actions();
        assert_eq!(hub.pending_mark(&local), None);
        assert!(
            hub.open_thread()
                .expect("open")
                .lines
                .iter()
                .any(|l| l.id == local)
        );
        assert!(hub.open_message_actions(&local).is_empty());
    }
}

#[test]
fn edit_of_a_reply_puts_only_the_own_words_into_the_composer() {
    let reply = ChatLine {
        own_text: Some("yes, at noon".into()),
        ..own("1001", "Bea Example\nlunch?\nyes, at noon")
    };
    let (mut hub, _) = hub_on(ProviderKind::TeamsOrg, vec![reply]);

    let prefill = hub
        .run_open_message_action("1001", MessageActionKind::Edit)
        .expect("edit");

    assert_eq!(prefill.as_deref(), Some("yes, at noon"));
}

#[test]
fn an_edit_locked_teams_message_keeps_its_other_actions() {
    let mentioning = ChatLine {
        edit_locked: true,
        ..own("1001", "Bea hi")
    };
    let (hub, _) = hub_on(ProviderKind::TeamsOrg, vec![mentioning]);

    let offered = kinds(&hub.open_message_actions("1001"));

    assert!(!offered.contains(&MessageActionKind::Edit));
    assert!(offered.contains(&MessageActionKind::Reply));
    assert!(offered.contains(&MessageActionKind::Delete));
    assert!(offered.contains(&MessageActionKind::React("like")));
}

fn hub_whose_edit_was_refused(language: InterfaceLanguage) -> HubController {
    let (mut hub, _) = hub_on(ProviderKind::TeamsOrg, vec![own("1001", "Bea hi")]);
    hub.interface_language = language;
    hub.run_open_message_action("1001", MessageActionKind::Edit)
        .expect("edit");
    hub.submit_open_composer(ADA, REFUSED).expect("save");
    hub.settle_open_history();
    hub
}

#[test]
fn a_refused_edit_says_why_in_german_and_stays_in_edit_mode() {
    let mut hub = hub_whose_edit_was_refused(InterfaceLanguage::German);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some(
            "Nicht gespeichert: Die Nachricht enthält Inhalte, die beim Bearbeiten verloren gingen. Bitte in Teams bearbeiten."
        )
    );
    assert_eq!(
        hub.take_saved_edit(),
        None,
        "nothing tells the composer to clear"
    );

    let account = AccountId("teams-org".into());
    hub.open_account_conversation(&account, BOB)
        .expect("switch away");
    assert_eq!(hub.composer_text_after_switch(REFUSED), Some(String::new()));
    hub.open_account_conversation(&account, ADA)
        .expect("switch back");

    assert_eq!(
        hub.composer_text_after_switch("").as_deref(),
        Some(REFUSED),
        "the typed text stays"
    );
    assert!(hub.open_composer_bar().is_some());
}

#[test]
fn a_refused_edit_says_why_in_english() {
    let hub = hub_whose_edit_was_refused(InterfaceLanguage::English);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some(
            "Not saved: the message holds content that editing would lose. Please edit it in Teams."
        )
    );
}

#[test]
fn copy_takes_the_shown_text_without_the_quote_and_with_its_code_blocks() {
    let reply = ChatLine {
        own_text: Some("yes, at noon\nor one".into()),
        ..theirs("1000", "Bea Example\nlunch?\nyes, at noon\nor one")
    };
    let code = ChatLine {
        parts: vec![xbabel_core::MessagePart::CodeBlock {
            source: "let a = 1;".into(),
            language: Some("rust".into()),
        }],
        ..own("1001", "like this:")
    };
    let (mut hub, log) = hub_on(ProviderKind::TeamsOrg, vec![reply, code]);

    assert_eq!(
        hub.open_message_copy_text("1000").as_deref(),
        Some("yes, at noon\nor one")
    );
    assert_eq!(
        hub.open_message_copy_text("1001").as_deref(),
        Some("like this:\nlet a = 1;")
    );
    let composer = hub.run_open_message_action("1000", MessageActionKind::Copy);
    assert_eq!(composer.expect("copy"), None);
    assert!(log.borrow().is_empty(), "nothing goes to the service");
}

#[test]
fn a_message_without_text_offers_no_copy() {
    let picture = ChatLine {
        parts: vec![xbabel_core::MessagePart::Image {
            url: "https://example.com/a.png".into(),
            alt: "a".into(),
        }],
        ..theirs("1000", " ")
    };
    let gone = ChatLine {
        deleted: true,
        ..theirs("1001", "gone")
    };
    let (hub, _) = hub_on(ProviderKind::TeamsOrg, vec![picture, gone]);

    assert!(!kinds(&hub.open_message_actions("1000")).contains(&MessageActionKind::Copy));
    assert_eq!(hub.open_message_copy_text("1000"), None);
    assert_eq!(hub.open_message_copy_text("1001"), None);
}
