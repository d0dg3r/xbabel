//! Babelfish in the background, at the **Hub** seam, with a model the test holds back.

use super::*;
use std::sync::Mutex;
use std::sync::mpsc::Sender;
use std::time::Duration;
use xbabel_core::{ChannelSummary, DraftProposalKind};
use xbabel_store::SqliteHubStore;

mod view_tests;

type Answer = Result<String, BabelfishError>;

/// Answers only when the test says so, and notes what it was asked.
struct HeldModel {
    answers: Mutex<Receiver<Answer>>,
    asked: Mutex<Sender<String>>,
}

impl HeldModel {
    fn answer(&self, request: String) -> Answer {
        let _ = self.asked.lock().unwrap().send(request);
        self.answers
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap_or_else(|_| Err(BabelfishError::new("the test gave no answer")))
    }
}

impl BabelfishLlm for HeldModel {
    fn summarize(&self, text: &str) -> Answer {
        self.answer(format!("summary: {text}"))
    }
    fn translate(&self, text: &str, lang: &str) -> Answer {
        self.answer(format!("{lang}: {text}"))
    }
}

struct Panicking;

impl BabelfishLlm for Panicking {
    fn summarize(&self, _: &str) -> Answer {
        panic!("model broke")
    }
    fn translate(&self, _: &str, _: &str) -> Answer {
        panic!("model broke")
    }
}

struct Held {
    hub: HubController,
    answers: Sender<Answer>,
    asked: Receiver<String>,
}

fn channel_summary(id: &str) -> ChannelSummary {
    ChannelSummary {
        id: id.into(),
        account_id: AccountId("teams:org:1".into()),
        title: id.into(),
        unread_count: 0,
        latest_line: String::new(),
        team_id: None,
        image: None,
    }
}

fn open(hub: &mut HubController, id: &str, text: &str) {
    hub.open_thread = Some(OpenThread {
        conversation_id: id.into(),
        lines: vec![ChatLine::plain("m1", text)],
    });
}

fn event(id: &str, title: &str) -> UnifiedEvent {
    UnifiedEvent {
        id: id.into(),
        title: title.into(),
        source_accounts: vec![AccountId("teams:org:1".into())],
        ..UnifiedEvent::default()
    }
}

/// A Hub with «ops» open, «ev-1» selected and a model that waits for the test.
fn held() -> Held {
    let config = HubConfig {
        babelfish: xbabel_store::BabelfishConfig {
            enabled: true,
            ..Default::default()
        },
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:1".into()),
            display_name: "Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.cached_channels = vec![channel_summary("ops"), channel_summary("random")];
    open(&mut hub, "ops", "Deploy landed");
    hub.cached_events = vec![event("ev-1", "Sprint Review"), event("ev-2", "Kickoff")];
    hub.select_event("ev-1");
    hub.set_context_filter(ContextFilter::Work);
    let (answers, answers_rx) = channel();
    let (asked_tx, asked) = channel();
    hub.babelfish.model = Some(Arc::new(HeldModel {
        answers: Mutex::new(answers_rx),
        asked: Mutex::new(asked_tx),
    }));
    Held {
        hub,
        answers,
        asked,
    }
}

impl Held {
    fn drafts(&self) -> Vec<DraftProposal> {
        self.hub.list_drafts_for_active_context().expect("drafts")
    }

    fn asked(&self) -> String {
        self.asked
            .recv_timeout(Duration::from_secs(5))
            .expect("the model was asked")
    }
}

type Start = fn(&mut HubController) -> Result<(), BabelfishError>;

const STARTS: [(Start, &str); 4] = [
    (
        |hub| hub.start_open_conversation_summary(),
        "summary: Deploy landed",
    ),
    (
        |hub| hub.start_open_conversation_translation(Some("fr")),
        "fr: Deploy landed",
    ),
    (
        |hub| hub.start_selected_event_summary(),
        "summary: Sprint Review",
    ),
    (
        |hub| hub.start_selected_event_translation(Some("fr")),
        "fr: Sprint Review",
    ),
];

#[test]
fn every_start_returns_before_the_model_answered() {
    for (start, request) in STARTS {
        let mut held = held();
        start(&mut held.hub).expect("start");
        assert_eq!(held.asked(), request);
        assert!(held.hub.babelfish_busy(), "{request}");
        assert!(held.hub.poll_babelfish().is_none(), "{request}");
        assert!(held.hub.babelfish_busy(), "a poll keeps the request");

        held.answers.send(Ok("answer".into())).expect("model waits");
        let draft = held.hub.settle_babelfish().expect("draft");
        assert_eq!(draft.body, "answer");
        assert_eq!(draft.kind, DraftProposalKind::ChatReply);
        assert!(!held.hub.babelfish_busy());
    }
}

#[test]
fn the_answer_becomes_one_draft() {
    let mut held = held();
    held.hub.start_open_conversation_summary().expect("start");
    held.answers.send(Ok("short".into())).expect("model waits");
    let draft = held.hub.settle_babelfish().expect("draft");
    assert!(held.hub.poll_babelfish().is_none());
    assert_eq!(held.drafts(), vec![draft]);
}

#[test]
fn the_draft_belongs_to_the_conversation_it_was_started_from() {
    let mut held = held();
    held.hub.start_open_conversation_summary().expect("start");
    held.asked();
    open(&mut held.hub, "random", "Lunch?");
    held.answers.send(Ok("short".into())).expect("model waits");
    let draft = held.hub.settle_babelfish().expect("draft");
    assert_eq!(draft.conversation_id.as_deref(), Some("ops"));
}

#[test]
fn the_draft_belongs_to_the_event_it_was_started_from() {
    let mut held = held();
    held.hub.cached_events[1].source_accounts = vec![AccountId("teams:org:2".into())];
    held.hub.start_selected_event_summary().expect("start");
    held.hub.select_event("ev-2");
    assert_eq!(held.asked(), "summary: Sprint Review");
    held.answers.send(Ok("short".into())).expect("model waits");
    let draft = held.hub.settle_babelfish().expect("draft");
    assert_eq!(draft.account_id, AccountId("teams:org:1".into()));
    assert_eq!(draft.conversation_id, None);
}

#[test]
fn a_second_start_does_nothing_while_one_runs() {
    let mut held = held();
    held.hub
        .set_interface_language(InterfaceLanguage::German)
        .expect("language");
    assert_eq!(
        held.hub.babelfish_control_label("Zusammenfassen"),
        "Zusammenfassen"
    );
    held.hub.start_open_conversation_summary().expect("start");
    held.asked();
    assert_eq!(
        held.hub.babelfish_control_label("Zusammenfassen"),
        "Babelfish arbeitet …"
    );

    for (start, _) in STARTS {
        start(&mut held.hub).expect("a second start is no error");
    }

    held.answers.send(Ok("first".into())).expect("model waits");
    held.answers.send(Ok("second".into())).expect("model waits");
    assert_eq!(held.hub.settle_babelfish().expect("draft").body, "first");
    assert!(held.asked.try_recv().is_err(), "the model was asked once");
    assert_eq!(held.drafts().len(), 1);
    assert_eq!(
        held.hub.babelfish_control_label("Zusammenfassen"),
        "Zusammenfassen"
    );
}

#[test]
fn a_failed_request_gives_its_error_and_frees_the_controls() {
    let mut held = held();
    held.hub.start_open_conversation_summary().expect("start");
    held.answers
        .send(Err(BabelfishError::new(xbabel_babelfish::OLLAMA_TIMED_OUT)))
        .expect("model waits");
    let err = held.hub.settle_babelfish().expect_err("timed out");
    held.hub
        .set_interface_language(InterfaceLanguage::German)
        .expect("language");
    assert_eq!(
        held.hub.settings_shown_message(&err.message),
        "Babelfish hat nicht rechtzeitig geantwortet."
    );
    assert!(!held.hub.babelfish_busy());
    assert!(held.drafts().is_empty());

    held.answers.send(Ok("again".into())).expect("model waits");
    held.hub.start_open_conversation_summary().expect("start");
    assert_eq!(held.hub.settle_babelfish().expect("draft").body, "again");
}

#[test]
fn a_model_that_breaks_frees_the_controls() {
    let mut held = held();
    held.hub.babelfish.model = Some(Arc::new(Panicking));
    held.hub.start_open_conversation_summary().expect("start");
    let err = held.hub.settle_babelfish().expect_err("no answer");
    held.hub
        .set_interface_language(InterfaceLanguage::German)
        .expect("language");
    assert_eq!(
        held.hub.settings_shown_message(&err.message),
        "Babelfish hat keine Antwort geliefert."
    );
    assert!(!held.hub.babelfish_busy());
}

#[test]
fn plain_http_to_another_machine_stays_refused() {
    let mut held = held();
    held.hub
        .set_interface_language(InterfaceLanguage::German)
        .expect("language");
    held.hub.config.babelfish.ollama_base_url = "http://ollama.example.org:11434".into();
    held.hub.babelfish.model = Some(ollama_model(held.hub.config.babelfish.clone()));
    held.hub.start_open_conversation_summary().expect("start");
    let err = held.hub.settle_babelfish().expect_err("refused");
    assert_eq!(err.message, xbabel_babelfish::OLLAMA_NOT_LOCAL);
    assert_eq!(
        held.hub.settings_shown_message(&err.message),
        held.hub.settings_ollama_url_not_local()
    );
    assert!(held.drafts().is_empty());
}

#[test]
fn a_babelfish_that_is_off_starts_nothing() {
    for (start, _) in STARTS {
        let mut held = held();
        held.hub.config.babelfish.enabled = false;
        let err = start(&mut held.hub).expect_err("off");
        assert_eq!(err.message, "Babelfish ist deaktiviert");
        assert!(!held.hub.babelfish_busy());
        assert!(held.asked.try_recv().is_err());
    }
}

#[test]
fn an_answer_after_babelfish_was_switched_off_is_dropped() {
    let mut held = held();
    held.hub.start_open_conversation_summary().expect("start");
    held.asked();
    held.hub.config.babelfish.enabled = false;
    assert!(held.hub.poll_babelfish().is_none());
    assert!(!held.hub.babelfish_busy());
    held.hub.config.babelfish.enabled = true;
    let _ = held.answers.send(Ok("late".into()));
    std::thread::sleep(Duration::from_millis(50));
    assert!(held.hub.poll_babelfish().is_none());
    assert!(held.drafts().is_empty());
}

#[test]
fn an_account_that_is_removed_takes_its_request_with_it() {
    let mut held = held();
    held.hub.start_open_conversation_summary().expect("start");
    held.asked();
    held.hub
        .remove_account(&AccountId("teams:org:1".into()))
        .expect("remove");
    assert!(!held.hub.babelfish_busy());
    let _ = held.answers.send(Ok("late".into()));
    std::thread::sleep(Duration::from_millis(50));
    assert!(held.hub.poll_babelfish().is_none());
    held.hub.set_context_filter(ContextFilter::All);
    assert!(held.drafts().is_empty());
}

/// The controls and the tick use these methods; nothing else asks the model.
#[test]
fn the_controls_start_and_the_tick_polls() {
    let thread = include_str!("../../ui_calendar/chat_thread.rs");
    let inspector = include_str!("../../ui_calendar/inspector.rs");
    let tick = include_str!("../../hub_tick.rs");
    for (source, call) in [
        (thread, "start_open_conversation_summary()"),
        (thread, "start_open_conversation_translation(None)"),
        (thread, "babelfish_busy()"),
        (inspector, "start_selected_event_summary()"),
        (inspector, "start_selected_event_translation(None)"),
        (inspector, "babelfish_busy()"),
        (tick, "poll_babelfish()"),
    ] {
        assert!(source.contains(call), "{call} missing");
    }
}
