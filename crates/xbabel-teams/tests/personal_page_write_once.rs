//! A page script that places a **Call** must run once: the **Session** repeats a failed read on a
//! fresh tab connection, and a repeated place would ring the other side twice.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::json;
use session::{
    App, BoxFuture, Diagnosis, OpenedTab, Session, SessionConfig, TabChannel, Transport,
};
use xbabel_teams::personal_call::{LivePersonalCallTransport, PersonalCallTransport};

/// A Personal page whose connection drops while the first script runs, and answers after that.
struct DroppingPage {
    scripts: Arc<AtomicUsize>,
}

impl Transport for DroppingPage {
    fn check(&self) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(&self, _: App, _: bool) -> BoxFuture<'_, session::Result<Option<OpenedTab>>> {
        let scripts = Arc::clone(&self.scripts);
        Box::pin(async move {
            let mut channel = TabChannel::new(false);
            tokio::spawn(async move {
                while let Some(mut cmd) = channel.commands.recv().await {
                    if !cmd.begin_dispatch() {
                        continue;
                    }
                    if cmd.method != "Runtime.evaluate" {
                        cmd.respond(Ok(json!({})));
                    } else if scripts.fetch_add(1, Ordering::SeqCst) == 0 {
                        cmd.respond(Err(session::Error::Cdp("websocket closed".into())));
                    } else {
                        cmd.respond(Ok(json!({ "result": { "value": { "placed": true } } })));
                    }
                }
            });
            Ok(Some((channel.control, channel.events)))
        })
    }

    fn wake(&self, _: App) -> BoxFuture<'_, session::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn diagnose(&self, _: &'static [App]) -> BoxFuture<'_, session::Result<Diagnosis>> {
        Box::pin(async { Ok(Diagnosis::default()) })
    }
}

#[test]
fn a_place_whose_connection_drops_is_not_sent_again() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let scripts = Arc::new(AtomicUsize::new(0));
    let session = runtime
        .block_on(Session::with_transport(
            Arc::new(DroppingPage {
                scripts: Arc::clone(&scripts),
            }),
            SessionConfig::for_personal(),
        ))
        .expect("personal page session");
    let mut transport = LivePersonalCallTransport::from_session(runtime.handle().clone(), session);

    let outcome = transport.place("19:me-personal_mia-personal@unq.gbl.spaces");

    assert!(outcome.is_err(), "nobody knows whether the Call was placed");
    assert_eq!(scripts.load(Ordering::SeqCst), 1);
}
