//! Org Account Presence publication through the Teams presence service (fake transport).

use std::sync::{Arc, Mutex};

use chatsvc::Result as ChatResult;
use chatsvc::cards::CardTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request, Scope};
use xbabel_core::{AccountId, PresenceProvider, PresenceStatus};
use xbabel_teams::org_presence::{OrgPresencePublisher, TeamsOrgLibraryPresence};

#[derive(Clone)]
struct Recorder {
    status: u16,
    body: Value,
    sent: Arc<Mutex<Vec<(Request, Scope)>>>,
}

impl Recorder {
    fn answering(status: u16, body: Value) -> Self {
        Self {
            status,
            body,
            sent: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn sent(&self) -> Vec<(Request, Scope)> {
        self.sent.lock().unwrap().clone()
    }
}

impl CardTransport for Recorder {
    async fn send(&self, request: Request, scope: Scope) -> ChatResult<ApiResponse> {
        self.sent.lock().unwrap().push((request, scope));
        Ok(ApiResponse {
            status: self.status,
            body: self.body.clone(),
            retry_after: None,
        })
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap()
}

fn publishing(
    runtime: &tokio::runtime::Runtime,
    recorder: &Recorder,
    start: PresenceStatus,
) -> TeamsOrgLibraryPresence {
    let transport = recorder.clone();
    let publisher = OrgPresencePublisher::with_transport(
        runtime.handle().clone(),
        move || transport.clone(),
        "8:orgid:me-guid",
    );
    TeamsOrgLibraryPresence::connected(AccountId("teams-org".into()), start)
        .with_publisher(publisher)
}

/// Starts one choice and waits for the answer the way a test may (the Hub never waits).
fn answer_to(
    provider: &mut TeamsOrgLibraryPresence,
    choice: PresenceStatus,
    sequence: u64,
) -> Result<(), xbabel_core::ProviderError> {
    provider.begin_presence_choice(choice, sequence);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if let Some((answered, answer)) = provider.take_presence_choice() {
            assert_eq!(answered, sequence);
            return answer;
        }
        assert!(std::time::Instant::now() < deadline, "choice answer");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn org_presence_accepts_a_choice_only_with_a_publisher_while_connected() {
    let runtime = runtime();
    let recorder = Recorder::answering(200, Value::Null);
    let plain =
        TeamsOrgLibraryPresence::connected(AccountId("teams-org".into()), PresenceStatus::Away);
    assert!(!plain.accepts_presence_choice());

    let mut provider = publishing(&runtime, &recorder, PresenceStatus::Away);
    assert!(provider.accepts_presence_choice());

    provider.mark_session_down();
    assert!(!provider.accepts_presence_choice());
}

#[test]
fn org_presence_choice_puts_forced_availability_and_reports_it() {
    let runtime = runtime();
    let recorder = Recorder::answering(200, Value::Null);
    let mut provider = publishing(&runtime, &recorder, PresenceStatus::Available);

    answer_to(&mut provider, PresenceStatus::Busy, 1).expect("Teams accepts Busy");

    let sent = recorder.sent();
    assert_eq!(sent.len(), 1);
    let (request, scope) = &sent[0];
    assert_eq!(request.method, Method::Put);
    assert_eq!(
        request.url,
        "https://presence.teams.microsoft.com/v1/me/forceavailability/"
    );
    assert_eq!(request.body, Some(json!({"availability": "Busy"})));
    assert_eq!(scope.resource, session::PRESENCE);
    assert_eq!(provider.current_presence().unwrap(), PresenceStatus::Busy);

    for (choice, body) in [
        (
            PresenceStatus::Available,
            json!({"availability": "Available"}),
        ),
        (PresenceStatus::Away, json!({"availability": "Away"})),
        (
            PresenceStatus::Offline,
            json!({"availability": "Offline", "activity": "OffWork"}),
        ),
    ] {
        answer_to(&mut provider, choice, 2).unwrap();
        let (request, _) = recorder.sent().pop().unwrap();
        assert_eq!(request.body, Some(body));
        assert_eq!(provider.current_presence().unwrap(), choice);
    }
}

#[test]
fn org_presence_rejection_keeps_the_previous_value() {
    let runtime = runtime();
    let recorder = Recorder::answering(500, json!({"error": "nope"}));
    let mut provider = publishing(&runtime, &recorder, PresenceStatus::Away);

    assert!(answer_to(&mut provider, PresenceStatus::Busy, 1).is_err());
    assert_eq!(provider.current_presence().unwrap(), PresenceStatus::Away);

    let before = recorder.sent().len();
    assert!(answer_to(&mut provider, PresenceStatus::InCall, 2).is_err());
    assert_eq!(recorder.sent().len(), before, "InCall sends no request");
}

#[test]
fn org_presence_refresh_reads_the_signed_in_account() {
    let runtime = runtime();
    let recorder = Recorder::answering(
        200,
        json!([{
            "mri": "8:orgid:me-guid",
            "presence": {"availability": "Busy", "activity": "Busy"}
        }]),
    );
    let mut provider = publishing(&runtime, &recorder, PresenceStatus::Offline);

    provider.begin_own_presence_read();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !provider.take_own_presence() {
        assert!(std::time::Instant::now() < deadline, "own Presence read");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(provider.current_presence().unwrap(), PresenceStatus::Busy);
    let (request, _) = recorder.sent().pop().unwrap();
    assert_eq!(
        request.url,
        "https://presence.teams.microsoft.com/v1/presence/getpresence/"
    );
    assert_eq!(request.body, Some(json!([{"mri": "8:orgid:me-guid"}])));
}

#[test]
fn a_choice_without_a_publisher_answers_on_the_first_take() {
    let mut plain =
        TeamsOrgLibraryPresence::connected(AccountId("teams-org".into()), PresenceStatus::Away);

    plain.begin_presence_choice(PresenceStatus::Busy, 7);

    let (sequence, answer) = plain.take_presence_choice().expect("answered at once");
    assert_eq!(sequence, 7);
    assert!(answer.is_err());
}
