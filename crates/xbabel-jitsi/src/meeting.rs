//! One Jitsi meeting from login to leave: conference request, MUC, Jingle, bridge channel.

use tokio::sync::mpsc;
use xbabel_core::{CallCommand, CallEvent, CallState};

use crate::caps;
use crate::deployment::Deployment;
use crate::login::{Xmpp, login};
use crate::ns;
use crate::ports::JitsiPorts;
use crate::provider::JitsiJoinOptions;
use crate::xml::{B, Elem, esc};
use crate::answer::answer_to_jingle;
use crate::media::{MediaEvent, MediaSession};
use crate::sources::expand_json_sources;
use calling::audio_io::AudioMode;

const FOCUS_ATTEMPTS: u32 = 10;
const ACCEPT_ID: &str = "session-accept-1";

pub(crate) struct Meeting {
    xmpp: Xmpp,
    deployment: Deployment,
    events: mpsc::UnboundedSender<CallEvent>,
    nick: String,
    muted: bool,
    audio_mode: AudioMode,
    media: Option<Jingle>,
    media_tx: mpsc::UnboundedSender<MediaEvent>,
    media_rx: mpsc::UnboundedReceiver<MediaEvent>,
}

/// The one Jingle session with the focus.
struct Jingle {
    session: MediaSession,
    sid: String,
    focus: String,
}

/// Run one meeting until it ends. Commands for it arrive on `commands`.
pub(crate) async fn run(
    ports: &JitsiPorts,
    options: &JitsiJoinOptions,
    deployment: Deployment,
    commands: &mut mpsc::UnboundedReceiver<CallCommand>,
    events: mpsc::UnboundedSender<CallEvent>,
) {
    let xmpp = match ports.transport.open(deployment.websocket.clone()).await {
        Ok(link) => login(link, &deployment.login_domain).await,
        Err(err) => Err(err),
    };
    let xmpp = match xmpp {
        Ok(x) => x,
        Err(err) => return fail(&events, err),
    };
    let (media_tx, media_rx) = mpsc::unbounded_channel();
    let mut meeting = Meeting {
        xmpp,
        deployment,
        events,
        nick: options.display_name.clone(),
        muted: false,
        audio_mode: options.audio,
        media: None,
        media_tx,
        media_rx,
    };
    if let Err(err) = meeting.request_conference(options).await {
        return fail(&meeting.events, err);
    }
    meeting.xmpp.send(meeting.presence(true));
    meeting.serve(commands).await;
}

fn disco_info_result(to: &str, id: &str, node: Option<&str>) -> String {
    let mut query = B::new("query")
        .a("xmlns", ns::DISCO_INFO)
        .opt("node", node)
        .c(B::new("identity")
            .a("category", "client")
            .a("type", "web")
            .a("name", caps::IDENTITY_NAME));
    for f in caps::FEATURES {
        query = query.c(B::new("feature").a("var", *f));
    }
    B::new("iq")
        .a("xmlns", ns::CLIENT)
        .a("type", "result")
        .a("to", to)
        .a("id", id)
        .c(query)
        .s()
}

fn terminate(to: &str, sid: &str, reason: &str, id: &str) -> String {
    B::new("iq")
        .a("xmlns", ns::CLIENT)
        .a("type", "set")
        .a("to", to)
        .a("id", id)
        .c(B::new("jingle")
            .a("xmlns", ns::JINGLE)
            .a("action", "session-terminate")
            .a("sid", sid)
            .c(B::new("reason").c(B::new(reason))))
        .s()
}

fn fail(events: &mpsc::UnboundedSender<CallEvent>, err: String) {
    let _ = events.send(CallEvent::Failed(err));
    let _ = events.send(CallEvent::State(CallState::Ended));
}

impl Meeting {
    fn muc_jid(&self) -> String {
        format!("{}/{}", self.deployment.room_jid(), self.xmpp.endpoint_id())
    }

    /// Our MUC presence: caps, `SourceInfo` with the mute state, nick. `join` adds the MUC `<x>`.
    fn presence(&self, join: bool) -> String {
        let ep = self.xmpp.endpoint_id();
        let source_info = format!(r#"{{"{ep}-a0":{{"muted":{}}}}}"#, self.muted);
        let mut p = B::new("presence")
            .a("xmlns", ns::CLIENT)
            .a("to", self.muc_jid());
        if join {
            p = p.c(B::new("x").a("xmlns", ns::MUC));
        }
        p.c(B::new("stats-id").t("xbabel"))
            .c(B::new("c")
                .a("xmlns", ns::CAPS)
                .a("hash", "sha-1")
                .a("node", caps::CAPS_NODE)
                .a("ver", caps::caps_ver()))
            .c(B::new("SourceInfo").t(&source_info))
            .c(B::new("jitsi_participant_codecList").t("vp8,vp9,h264,av1"))
            .c(B::new("nick").a("xmlns", ns::NICK).t(&self.nick))
            .c(B::new("audiomuted").t(if self.muted { "true" } else { "false" }))
            .c(B::new("videomuted").t("true"))
            .s()
    }

    /// Serve the joined room until the meeting ends.
    async fn serve(&mut self, commands: &mut mpsc::UnboundedReceiver<CallCommand>) {
        loop {
            tokio::select! {
                frame = self.xmpp.next() => {
                    let Some(e) = frame else {
                        let _ = self.events.send(CallEvent::State(CallState::Ended));
                        return;
                    };
                    if e.name == "iq" {
                        self.on_iq(&e).await;
                    }
                }
                Some(_ev) = self.media_rx.recv() => {}
                cmd = commands.recv() => {
                    match cmd {
                        Some(CallCommand::SetMuted(muted)) => self.set_muted(muted),
                        Some(CallCommand::Hangup) | None => {
                            self.leave().await;
                            return;
                        }
                        Some(_) => {}
                    }
                }
            }
        }
    }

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

    fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        if let Some(jingle) = &self.media {
            jingle.session.set_muted(muted);
        }
        self.xmpp.send(self.presence(false));
        let _ = self.events.send(CallEvent::Muted(muted));
    }

    /// `session-terminate` to the focus, MUC unavailable, media closed, **Call** ended.
    async fn leave(&mut self) {
        if let Some(jingle) = self.media.take() {
            self.xmpp.send(terminate(&jingle.focus, &jingle.sid, "success", "terminate-1"));
            jingle.session.close().await;
        }
        self.xmpp.send(
            B::new("presence")
                .a("xmlns", ns::CLIENT)
                .a("type", "unavailable")
                .a("to", self.muc_jid())
                .s(),
        );
        let _ = self.events.send(CallEvent::State(CallState::Ended));
    }

    fn iq_result(&self, to: &str, id: &str) -> String {
        B::new("iq")
            .a("xmlns", ns::CLIENT)
            .a("type", "result")
            .a("to", to)
            .a("id", id)
            .s()
    }

    async fn on_iq(&mut self, e: &Elem) {
        let ty = e.a("type");
        if ty == "result" && e.a("id") == ACCEPT_ID {
            let _ = self.events.send(CallEvent::State(CallState::Connected));
        }
        if ty == "result" || ty == "error" {
            return;
        }
        let from = e.a("from").to_string();
        if let Some(q) = e.child_ns("query", ns::DISCO_INFO) {
            self.xmpp.send(disco_info_result(&from, e.a("id"), q.attr("node")));
            return;
        }
        self.xmpp.send(self.iq_result(&from, e.a("id")));
        let Some(jingle) = e.child_ns("jingle", ns::JINGLE) else {
            return;
        };
        let mut jingle = jingle.clone();
        expand_json_sources(&mut jingle);
        let from_focus = from == format!("{}/focus", self.deployment.room_jid());
        match (jingle.a("action"), from_focus) {
            ("session-initiate", true) => self.accept(&from, &jingle).await,
            // P2P is declined: media always runs through the JVB.
            ("session-initiate", false) => {
                self.xmpp.send(terminate(&from, jingle.a("sid"), "decline", "decline-1"));
            }
            _ => {}
        }
    }

    /// Answer the focus offer on `libwebrtc` and send `session-accept`.
    async fn accept(&mut self, from: &str, jingle: &Elem) {
        let answered =
            MediaSession::answer(jingle, self.audio_mode, self.muted, self.media_tx.clone()).await;
        let (session, local) = match answered {
            Ok(x) => x,
            Err(err) => {
                let _ = self.events.send(CallEvent::Failed(err));
                return;
            }
        };
        let sid = jingle.a("sid").to_string();
        let accept = format!(
            r#"<iq xmlns="jabber:client" type="set" to="{to}" id="{ACCEPT_ID}"><jingle xmlns="{jns}" action="session-accept" initiator="{init}" responder="{me}" sid="{sid}">{body}</jingle></iq>"#,
            to = esc(from),
            jns = ns::JINGLE,
            init = esc(jingle.attr("initiator").unwrap_or(from)),
            me = esc(&self.xmpp.jid),
            sid = esc(&sid),
            body = answer_to_jingle(&local, &self.xmpp.endpoint_id()),
        );
        self.xmpp.send(accept);
        self.media = Some(Jingle {
            session,
            sid,
            focus: from.to_string(),
        });
    }
}
