//! Test support: a `Signaling` whose page requests go to the test, which answers each one
//! when it wants. Drives the real signaling requests without a browser.

use std::sync::Arc;

use serde_json::{Value, json};
use session::{
    App, BoxFuture, Diagnosis, OpenedTab, Session, SessionConfig, TabChannel, TabCommand, Transport,
};
use tokio::sync::mpsc;

use crate::signaling::{Signaling, TenantRouting};
use crate::timeline::Timeline;

/// A Teams tab that hands every page request to the test.
struct RecordingTab {
    requests: mpsc::UnboundedSender<TabCommand>,
}

impl Transport for RecordingTab {
    fn check(&self) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(
        &self,
        app: App,
        _with_events: bool,
    ) -> BoxFuture<'_, session::Result<Option<OpenedTab>>> {
        let requests = self.requests.clone();
        Box::pin(async move {
            if app != App::Teams {
                return Ok(None);
            }
            let TabChannel {
                control,
                mut commands,
                ..
            } = TabChannel::new(false);
            tokio::spawn(async move {
                while let Some(command) = commands.recv().await {
                    if command.method == "Runtime.evaluate" {
                        let _ = requests.send(command);
                    } else {
                        command.respond(Ok(json!({})));
                    }
                }
            });
            Ok(Some((control, None)))
        })
    }

    fn wake(&self, _app: App) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn diagnose(&self, _: &'static [App]) -> BoxFuture<'_, session::Result<Diagnosis>> {
        Box::pin(async { Ok(Diagnosis::default()) })
    }
}

/// A `Session` over the recording tab.
pub(super) async fn recording_session() -> Session {
    let (sender, _requests) = mpsc::unbounded_channel();
    let tab = Arc::new(RecordingTab { requests: sender });
    Session::with_transport(tab, SessionConfig::default())
        .await
        .expect("session")
}

/// A `Signaling` over the recording tab, and the page requests it sends.
pub(super) async fn recording_signaling() -> (Signaling, mpsc::UnboundedReceiver<TabCommand>) {
    let (sender, requests) = mpsc::unbounded_channel();
    let tab = Arc::new(RecordingTab { requests: sender });
    let session = Session::with_transport(tab, SessionConfig::default())
        .await
        .expect("session");
    let signaling = Signaling::new(
        session.clone(),
        session,
        TenantRouting::default(),
        Timeline::new(false),
    );
    (signaling, requests)
}

/// The script the page was asked to run: it carries the request's method, URL and body.
pub(super) fn expression(command: &TabCommand) -> String {
    command.params["expression"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

/// Answers one page request with one HTTP result.
pub(super) fn answer(command: TabCommand, status: u16, body: Value) {
    command.respond(Ok(json!({"result": {"value": {
        "results": [{"status": status, "body": body, "retryAfter": null}]
    }}})));
}
