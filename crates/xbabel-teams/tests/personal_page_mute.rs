//! Mute of a Personal **Call** presses the page's own mic button (teams-personal-1to1-ring
//! ticket 06): «Mute mic» mutes, «Unmute mic» unmutes. A page that already shows the wanted
//! state is not pressed again.

use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use session::{
    App, BoxFuture, Diagnosis, OpenedTab, Session, SessionConfig, TabChannel, Transport,
};
use xbabel_teams::personal_call::{LivePersonalCallTransport, PersonalCallTransport};

/// A Personal page that records every script and answers each with `answer`.
struct ScriptedPersonalPage {
    expressions: Arc<Mutex<Vec<String>>>,
    answer: Value,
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
        let answer = self.answer.clone();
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
                        cmd.respond(Ok(json!({ "result": { "value": answer.clone() } })));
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

/// A runtime, a live Personal transport on a page that answers every script with `answer`,
/// and the scripts that page ran.
fn transport_on_a_page(
    answer: Value,
) -> (
    tokio::runtime::Runtime,
    LivePersonalCallTransport,
    Arc<Mutex<Vec<String>>>,
) {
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
    let transport = LivePersonalCallTransport::from_session(runtime.handle().clone(), session);
    (runtime, transport, expressions)
}

fn recorded(expressions: &Arc<Mutex<Vec<String>>>) -> String {
    expressions.lock().expect("expressions").join("\n")
}

#[test]
fn muting_a_call_on_the_page_presses_its_mute_mic_button() {
    let (_runtime, mut transport, expressions) = transport_on_a_page(json!({ "pressed": true }));

    transport.set_muted(true).expect("the page muted the mic");

    let recorded = recorded(&expressions);
    assert!(
        recorded.contains(r#""press":"Mute mic""#),
        "mute presses the page's «Mute mic», got {recorded}"
    );
    assert!(
        !recorded.contains("cookie")
            && !recorded.contains("Storage")
            && !recorded.contains("token"),
        "the mic script reads and clicks DOM only, got {recorded}"
    );
}

#[test]
fn unmuting_a_call_on_the_page_presses_its_unmute_mic_button() {
    let (_runtime, mut transport, expressions) = transport_on_a_page(json!({ "pressed": true }));

    transport
        .set_muted(false)
        .expect("the page unmuted the mic");

    let recorded = recorded(&expressions);
    assert!(
        recorded.contains(r#""press":"Unmute mic""#),
        "unmute presses the page's «Unmute mic», got {recorded}"
    );
}

#[test]
fn muting_a_page_that_already_shows_unmute_mic_presses_nothing() {
    let (_runtime, mut transport, expressions) =
        transport_on_a_page(json!({ "pressed": false, "already": true }));

    transport
        .set_muted(true)
        .expect("a page that is already muted stays muted");

    let recorded = recorded(&expressions);
    assert!(
        recorded.contains(r#""shown":"Unmute mic""#),
        "the mic script first looks for the muted label and then presses nothing, got {recorded}"
    );
}

#[test]
fn a_page_without_a_mic_control_fails_the_mute_with_a_plain_error() {
    let (_runtime, mut transport, _expressions) = transport_on_a_page(json!({ "pressed": false }));

    let error = transport
        .set_muted(true)
        .expect_err("without the page's mic button nothing is muted");

    assert_eq!(
        error.message,
        "Personal page shows no mic control for this Call"
    );
}
