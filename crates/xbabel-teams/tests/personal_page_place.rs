//! A Personal **Call** is placed on the page itself (teams-personal-1to1-ring ticket 04): a page
//! script opens the 1:1 **Conversation** there and presses the page's own call button. Outside a
//! **Call** the page parks on the self chat «Notes» (ticket 05), so it reads no message for the user.

use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use session::{
    App, BoxFuture, Diagnosis, OpenedTab, Session, SessionConfig, TabChannel, Transport,
};
use xbabel_core::{AccountId, CallEndKind, CallEvent, CallProvider};
use xbabel_teams::personal_call::{
    LivePersonalCallTransport, PersonalCallTransport, TeamsPersonalLibraryCall, park_personal_page,
    settle_personal_page_park,
};

/// A Personal page that records every script and answers each with the current `answer`.
struct ScriptedPersonalPage {
    expressions: Arc<Mutex<Vec<String>>>,
    answer: Arc<Mutex<Value>>,
}

impl Transport for ScriptedPersonalPage {
    fn check(&self) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(
        &self,
        app: App,
        _with_events: bool,
    ) -> BoxFuture<'_, session::Result<Option<OpenedTab>>> {
        let expressions = Arc::clone(&self.expressions);
        let answer = Arc::clone(&self.answer);
        Box::pin(async move {
            if app != App::Personal {
                return Ok(None);
            }
            let mut channel = TabChannel::new(false);
            tokio::spawn(async move {
                while let Some(cmd) = channel.commands.recv().await {
                    if cmd.method == "Runtime.evaluate" {
                        if let Some(expression) = cmd.params["expression"].as_str() {
                            expressions
                                .lock()
                                .expect("expressions")
                                .push(expression.to_owned());
                        }
                        let value = answer.lock().expect("answer").clone();
                        cmd.respond(Ok(json!({ "result": { "value": value } })));
                    } else {
                        cmd.respond(Ok(json!({})));
                    }
                }
            });
            Ok(Some((channel.control, channel.events)))
        })
    }

    fn wake(&self, _app: App) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn diagnose(&self, _: &'static [App]) -> BoxFuture<'_, session::Result<Diagnosis>> {
        Box::pin(async { Ok(Diagnosis::default()) })
    }
}

const MIA: &str = "19:me-personal_mia-personal@unq.gbl.spaces";

/// A live Personal transport on a page that answers every script with `answer`.
fn transport_on_a_page(
    answer: Value,
) -> (
    tokio::runtime::Runtime,
    LivePersonalCallTransport,
    Arc<Mutex<Vec<String>>>,
) {
    let (runtime, transport, expressions, _answer) = transport_on_a_changing_page(answer);
    (runtime, transport, expressions)
}

/// A runtime, the transport on its page, the scripts the page ran, and the page's answer.
type ChangingPage = (
    tokio::runtime::Runtime,
    LivePersonalCallTransport,
    Arc<Mutex<Vec<String>>>,
    Arc<Mutex<Value>>,
);

/// Like `transport_on_a_page`; the test can change the page's answer later.
fn transport_on_a_changing_page(answer: Value) -> ChangingPage {
    let answer = Arc::new(Mutex::new(answer));
    let (runtime, session, expressions) = page_session(Arc::clone(&answer));
    let transport = LivePersonalCallTransport::from_session(runtime.handle().clone(), session);
    (runtime, transport, expressions, answer)
}

/// A runtime, a Personal **Session** on a page that answers every script with `answer`, and
/// the scripts that page ran.
fn page_session(
    answer: Arc<Mutex<Value>>,
) -> (tokio::runtime::Runtime, Session, Arc<Mutex<Vec<String>>>) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let expressions = Arc::new(Mutex::new(Vec::new()));
    let session = runtime
        .block_on(Session::with_transport(
            Arc::new(ScriptedPersonalPage {
                expressions: Arc::clone(&expressions),
                answer,
            }),
            SessionConfig::for_personal(),
        ))
        .expect("personal page session");
    (runtime, session, expressions)
}

#[test]
fn placing_on_a_live_page_presses_the_audio_call_button_of_that_conversation() {
    let (_runtime, mut transport, expressions) = transport_on_a_page(json!({ "placed": true }));

    transport.place(MIA).expect("the page placed the Call");

    let recorded = expressions.lock().expect("expressions").join("\n");
    assert!(
        recorded.contains("chat-call-audio-button") && recorded.contains(MIA),
        "the place script presses the audio call button of Mia's Conversation, got {recorded}"
    );
    assert!(
        !recorded.contains("cpconv") && !recorded.contains("trap/tokens"),
        "the page builds the invitation; Rust posts and fetches nothing, got {recorded}"
    );
}

#[test]
fn a_conversation_the_page_does_not_list_fails_the_place_with_a_plain_error() {
    let (_runtime, transport, _expressions) =
        transport_on_a_page(json!({ "placed": false, "reason": "not-listed" }));
    let mut call =
        TeamsPersonalLibraryCall::with_transport(AccountId("teams-personal".into()), transport);

    let error = call
        .place_call(MIA)
        .expect_err("a Conversation the page does not list cannot be called");

    assert_eq!(
        error.message,
        "Personal page does not list this Conversation, so it cannot call it"
    );
    assert!(call.call_state().is_none());
}

#[test]
fn a_call_button_the_page_never_shows_fails_the_place_with_a_plain_error() {
    let (_runtime, mut transport, _expressions) =
        transport_on_a_page(json!({ "placed": false, "reason": "no-button" }));

    let error = transport
        .place(MIA)
        .expect_err("without the page's call button there is no Call");

    assert_eq!(
        error.message,
        "Personal page shows no call button for this Conversation"
    );
}

fn wait_until(mut done: impl FnMut() -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !done() {
        assert!(std::time::Instant::now() < deadline, "timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// Call-controls reads the page has started so far.
fn controls_reads(expressions: &Arc<Mutex<Vec<String>>>) -> usize {
    expressions
        .lock()
        .expect("expressions")
        .iter()
        .filter(|script| script.contains("inCall"))
        .count()
}

#[test]
fn a_placed_call_is_connected_once_the_page_drops_its_calling_status() {
    let (_runtime, mut transport, expressions, answer) =
        transport_on_a_changing_page(json!({ "placed": true, "state": "dialing" }));
    transport.place(MIA).expect("the page placed the Call");

    // A read is taken when the next one starts: two started means the dialing one was seen.
    wait_until(|| {
        transport.observe_page_call();
        controls_reads(&expressions) >= 2
    });
    assert!(
        !transport.remote_connected(),
        "Calling … on the page is not yet a connected Call"
    );
    *answer.lock().expect("answer") = json!({ "state": "inCall" });
    wait_until(|| {
        transport.observe_page_call();
        transport.remote_connected()
    });

    let recorded = expressions.lock().expect("expressions").join("\n");
    assert!(
        recorded.contains("call-status"),
        "the controls read tells dialing from in-call by the page's call status, got {recorded}"
    );
}

#[test]
fn parking_the_page_clicks_the_notes_chat_when_another_chat_is_open() {
    let (runtime, session, expressions) = page_session(Arc::new(Mutex::new(json!({
        "parked": true
    }))));

    runtime
        .block_on(park_personal_page(&session))
        .expect("the page parked on «Notes»");

    let recorded = expressions.lock().expect("expressions").join("\n");
    assert!(
        recorded.contains("\"48:notes\"")
            && recorded.contains("data-fui-tree-item-value")
            && recorded.contains("chat-header-"),
        "the park script opens the «Notes» treeitem when a chat header shows, got {recorded}"
    );
    assert!(
        !recorded.contains("cookie")
            && !recorded.contains("Storage")
            && !recorded.contains("token"),
        "the park script reads and clicks DOM only, got {recorded}"
    );
}

#[test]
fn a_page_that_does_not_list_notes_reports_that_it_stays_on_its_chat() {
    let (runtime, session, _expressions) = page_session(Arc::new(Mutex::new(json!({
        "parked": false,
        "reason": "not-listed"
    }))));

    let error = runtime
        .block_on(park_personal_page(&session))
        .expect_err("without «Notes» in the list the page cannot park");

    assert_eq!(
        error.message,
        "Personal page does not list «Notes», so it stays on its chat"
    );
}

/// Park scripts the page ran so far.
fn park_checks(expressions: &Arc<Mutex<Vec<String>>>) -> usize {
    expressions
        .lock()
        .expect("expressions")
        .iter()
        .filter(|script| script.contains("\"48:notes\""))
        .count()
}

#[test]
fn settling_the_park_checks_again_while_the_page_still_shows_another_chat() {
    // Live 2026-12-10: Teams reopened the last chat after a one-shot park on attach.
    let (runtime, session, expressions) = page_session(Arc::new(Mutex::new(json!({
        "parked": true,
        "open": "other"
    }))));

    runtime
        .block_on(settle_personal_page_park(
            &session,
            3,
            std::time::Duration::from_millis(1),
        ))
        .expect("the page parked");

    assert_eq!(park_checks(&expressions), 3);
}

#[test]
fn settling_the_park_stops_once_the_page_shows_notes() {
    let (runtime, session, expressions) = page_session(Arc::new(Mutex::new(json!({
        "parked": true,
        "open": "notes"
    }))));

    runtime
        .block_on(settle_personal_page_park(
            &session,
            5,
            std::time::Duration::from_millis(1),
        ))
        .expect("the page is on «Notes»");

    assert_eq!(park_checks(&expressions), 1);
}

/// Places a Personal **Call** to Mia on a page that then shows `ending` instead of dialing.
/// Returns once the page call ended, with the **Call**, the scripts the page ran, and the runtime.
fn placed_call_that_ends_on(
    ending: Value,
) -> (
    tokio::runtime::Runtime,
    TeamsPersonalLibraryCall<LivePersonalCallTransport>,
    Arc<Mutex<Vec<String>>>,
) {
    let (runtime, transport, expressions, answer) =
        transport_on_a_changing_page(json!({ "placed": true, "state": "dialing" }));
    let mut call =
        TeamsPersonalLibraryCall::with_transport(AccountId("teams-personal".into()), transport);
    call.place_call(MIA).expect("the page placed the Call");
    let _ = call.drain_call_events();
    wait_until(|| {
        call.page_call_ended();
        controls_reads(&expressions) >= 2
    });
    *answer.lock().expect("answer") = ending;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !call.page_call_ended() {
        assert!(
            std::time::Instant::now() < deadline,
            "the page's end screen never ended the placed Call"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    (runtime, call, expressions)
}

#[test]
fn a_placed_call_that_ends_on_the_declined_retry_screen_reports_declined() {
    // Live 2026-12-10 17:47: the callee declined; the page showed `calling-retry-screen`
    // with the alert text «Declined» and a Dismiss button.
    let (_runtime, mut call, _expressions) =
        placed_call_that_ends_on(json!({ "state": "retry", "declined": true }));

    assert_eq!(
        call.drain_call_events(),
        vec![CallEvent::EndKind(CallEndKind::Declined)]
    );
}

#[test]
fn a_placed_call_that_ends_on_a_retry_screen_with_another_alert_reports_unavailable() {
    let (_runtime, mut call, _expressions) =
        placed_call_that_ends_on(json!({ "state": "retry", "declined": false }));

    assert_eq!(
        call.drain_call_events(),
        vec![CallEvent::EndKind(CallEndKind::Unavailable)]
    );
}

/// Scripts the page ran that press the retry screen's Dismiss button.
fn dismiss_presses(expressions: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    expressions
        .lock()
        .expect("expressions")
        .iter()
        .filter(|script| script.contains("calling-retry-cancelbutton"))
        .cloned()
        .collect()
}

#[test]
fn ending_on_the_retry_screen_presses_its_dismiss_button_once() {
    let (_runtime, mut call, expressions) =
        placed_call_that_ends_on(json!({ "state": "retry", "declined": true }));
    // The page may still show the retry screen for a few reads after the end.
    let reads = controls_reads(&expressions);
    wait_until(|| {
        call.page_call_ended();
        controls_reads(&expressions) >= reads + 2
    });

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while dismiss_presses(&expressions).is_empty() {
        assert!(
            std::time::Instant::now() < deadline,
            "the Provider never pressed Dismiss on the retry screen"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let presses = dismiss_presses(&expressions);
    assert_eq!(presses.len(), 1, "Dismiss is pressed once, got {presses:?}");
    assert!(
        !presses[0].contains("cookie")
            && !presses[0].contains("Storage")
            && !presses[0].contains("token"),
        "the Dismiss script reads and clicks DOM only, got {presses:?}"
    );
}
