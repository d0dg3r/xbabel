//! One Jitsi meeting from login to leave: conference request, MUC, Jingle, bridge channel.

use tokio::sync::mpsc;
use xbabel_core::{CallCommand, CallEvent, CallState};

use crate::deployment::Deployment;
use crate::login::{Xmpp, login};
use crate::ns;
use crate::ports::JitsiPorts;
use crate::provider::JitsiJoinOptions;
use crate::xml::B;

const FOCUS_ATTEMPTS: u32 = 10;

pub(crate) struct Meeting {
    xmpp: Xmpp,
    deployment: Deployment,
    events: mpsc::UnboundedSender<CallEvent>,
}

/// Run one meeting until it ends. Commands for it arrive on `commands`.
pub(crate) async fn run(
    ports: &JitsiPorts,
    options: &JitsiJoinOptions,
    deployment: Deployment,
    commands: &mut mpsc::UnboundedReceiver<CallCommand>,
    events: mpsc::UnboundedSender<CallEvent>,
) {
    let _ = commands;
    let xmpp = match ports.transport.open(deployment.websocket.clone()).await {
        Ok(link) => login(link, &deployment.login_domain).await,
        Err(err) => Err(err),
    };
    let xmpp = match xmpp {
        Ok(x) => x,
        Err(err) => return fail(&events, err),
    };
    let mut meeting = Meeting {
        xmpp,
        deployment,
        events,
    };
    if let Err(err) = meeting.request_conference(options).await {
        fail(&meeting.events, err);
    }
}

fn fail(events: &mpsc::UnboundedSender<CallEvent>, err: String) {
    let _ = events.send(CallEvent::Failed(err));
    let _ = events.send(CallEvent::State(CallState::Ended));
}

impl Meeting {
    /// Ask Jicofo for the conference, retrying while it answers `ready=false`.
    async fn request_conference(&mut self, options: &JitsiJoinOptions) -> Result<(), String> {
        let ep = self.xmpp.endpoint_id();
        for attempt in 1..=FOCUS_ATTEMPTS {
            let id = format!("focus-{attempt}");
            let iq = B::new("iq")
                .a("xmlns", ns::CLIENT)
                .a("type", "set")
                .a("to", &self.deployment.focus)
                .a("id", &id)
                .c(B::new("conference")
                    .a("xmlns", ns::FOCUS)
                    .a("room", self.deployment.room_jid())
                    .a("machine-uid", format!("xbabel-{ep}"))
                    .c(B::new("property").a("name", "rtcstatsEnabled").a("value", "false"))
                    .c(B::new("property").a("name", "visitors-version").a("value", "1")));
            self.xmpp.send(iq.s());
            let resp = loop {
                let e = self.xmpp.next().await.ok_or("XMPP-WebSocket geschlossen")?;
                if e.name == "iq" && e.a("id") == id {
                    break e;
                }
            };
            if resp.a("type") == "error" {
                return Err("Konferenzanfrage abgelehnt".into());
            }
            if resp.child("conference").map(|c| c.a("ready")) == Some("true") {
                return Ok(());
            }
            tokio::time::sleep(options.focus_retry).await;
        }
        Err("Jicofo wurde nicht bereit".into())
    }
}
