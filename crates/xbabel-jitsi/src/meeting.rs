//! One Jitsi meeting from login to leave: conference request, MUC, Jingle, bridge channel.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use calling::CallUpdate;
use calling::video_frame::{self, VideoHub};
use tokio::sync::mpsc;
use xbabel_core::{
    CallCommand, CallEvent, CallState, MeetingRefusal, MicSettings, VideoKey, VideoPicture,
};

use crate::answer::answer_to_jingle;
use crate::bridge::Order;
use crate::caps;
use crate::chat;
use crate::colibri;
use crate::deployment::Deployment;
use crate::login::{Xmpp, login};
use crate::media::{MediaCounters, MediaEvent, MediaSession, spawn_video_pump};
use crate::ns;
use crate::ports::{CallAudioDevices, JitsiPorts, off_worker};
use crate::provider::JitsiJoinOptions;
use crate::reactions;
use crate::refusal::{classify, classify_conference_reply};
use crate::remote_sdp::RemoteSdp;
use crate::roster::Roster;
use crate::sources::expand_json_sources;
use crate::xml::{B, Elem, esc};
use calling::audio_io::AudioMode;

const FOCUS_ATTEMPTS: u32 = 10;
const STATS_EVERY: Duration = Duration::from_secs(2);
const ACCEPT_ID: &str = "session-accept-1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flow {
    Going,
    Ended,
}

pub(crate) struct Meeting {
    xmpp: Xmpp,
    deployment: Deployment,
    events: mpsc::UnboundedSender<CallEvent>,
    nick: String,
    muted: bool,
    mic: MicSettings,
    audio_mode: AudioMode,
    media: Option<Jingle>,
    media_tx: mpsc::UnboundedSender<MediaEvent>,
    media_rx: mpsc::UnboundedReceiver<MediaEvent>,
    counters: Arc<MediaCounters>,
    devices: Arc<dyn CallAudioDevices>,
    roster: Roster,
    video: Arc<VideoHub>,
    video_rx: mpsc::UnboundedReceiver<CallUpdate>,
    pumps: Vec<tokio::task::JoinHandle<()>>,
    /// The **Participant** each decoding m-line showed last, by mid.
    video_owners: HashMap<String, String>,
    /// **MeetingChat** lines received so far; numbers the next line id.
    chat_seq: u64,
    /// The focus acknowledged `session-accept`: media is up and an end is no longer a refusal.
    connected: bool,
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
    password: Option<&str>,
    commands: &mut mpsc::UnboundedReceiver<Order>,
    events: mpsc::UnboundedSender<CallEvent>,
    counters: Arc<MediaCounters>,
) {
    let connect = async {
        let link = ports.transport.open(deployment.websocket.clone()).await?;
        login(link, &deployment.login_domain).await
    };
    // A transport or login failure, or a server that never answers: the meeting is
    // unavailable natively, and the **Hub** falls back to the **MeetingStage**.
    let Ok(Ok(xmpp)) = tokio::time::timeout(options.connect_timeout, connect).await else {
        return refuse(&events, MeetingRefusal::Unavailable);
    };
    let (media_tx, media_rx) = mpsc::unbounded_channel();
    let roster = Roster::new(&deployment.room_jid(), &xmpp.endpoint_id());
    let (video_tx, video_rx) = mpsc::unbounded_channel();
    let mut meeting = Meeting {
        xmpp,
        deployment,
        events,
        nick: options.display_name.clone(),
        muted: false,
        mic: MicSettings::default(),
        audio_mode: options.audio,
        media: None,
        media_tx,
        media_rx,
        counters,
        devices: ports.devices.clone(),
        roster,
        video: VideoHub::new(video_tx),
        video_rx,
        pumps: Vec::new(),
        video_owners: HashMap::new(),
        chat_seq: 0,
        connected: false,
    };
    if let Err(refusal) = meeting.request_conference(options).await {
        return refuse(&meeting.events, refusal);
    }
    meeting.xmpp.send(meeting.join_presence(password));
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

/// The meeting cannot be joined natively: report why, then end the **Call**.
pub(crate) fn refuse(events: &mpsc::UnboundedSender<CallEvent>, refusal: MeetingRefusal) {
    let _ = events.send(CallEvent::Refused(refusal));
    let _ = events.send(CallEvent::State(CallState::Ended));
}

impl Meeting {
    fn muc_jid(&self) -> String {
        format!("{}/{}", self.deployment.room_jid(), self.xmpp.endpoint_id())
    }

    /// The MUC join: our presence with the MUC `<x>`, carrying the room password if there is one.
    fn join_presence(&self, password: Option<&str>) -> String {
        let mut x = B::new("x").a("xmlns", ns::MUC);
        if let Some(password) = password {
            x = x.c(B::new("password").t(password));
        }
        self.presence(Some(x))
    }

    /// Our MUC presence: caps, `SourceInfo` with the mute state, nick. A join adds the MUC `<x>`.
    fn presence(&self, join: Option<B>) -> String {
        let ep = self.xmpp.endpoint_id();
        let source_info = format!(r#"{{"{ep}-a0":{{"muted":{}}}}}"#, self.muted);
        let mut p = B::new("presence")
            .a("xmlns", ns::CLIENT)
            .a("to", self.muc_jid());
        if let Some(x) = join {
            p = p.c(x);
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
    async fn serve(&mut self, commands: &mut mpsc::UnboundedReceiver<Order>) {
        let mut stats = tokio::time::interval(STATS_EVERY);
        loop {
            tokio::select! {
                _ = stats.tick() => {
                    if let Some(jingle) = &self.media {
                        let packets = jingle.session.received_audio_packets().await;
                        self.counters.audio_packets.store(packets, Ordering::Relaxed);
                    }
                }
                frame = self.xmpp.next() => {
                    let Some(e) = frame else {
                        return self.closed().await;
                    };
                    if let Some(refusal) = classify(&e) {
                        return self.refuse(refusal).await;
                    }
                    if e.name == "iq" && self.on_iq(&e).await == Flow::Ended {
                        return;
                    }
                    if e.name == "presence" {
                        self.on_presence(&e);
                    }
                    if e.name == "message" {
                        self.on_message(&e);
                    }
                }
                Some(_) = self.video_rx.recv() => self.on_video(),
                Some(ev) = self.media_rx.recv() => {
                    if let Some(message) = self.on_media(ev) {
                        if let Some(reaction) = reactions::from_bridge(&message) {
                            let _ = self.events.send(reaction);
                        }
                        if self.roster.on_bridge(&message) {
                            let _ = self
                                .events
                                .send(CallEvent::ParticipantMarks(self.roster.marks()));
                        }
                        self.update_sources(|r| r.apply_source_map(&message)).await;
                    }
                }
                order = commands.recv() => {
                    let cmd = match order {
                        Some(Order::Command(cmd)) => Some(cmd),
                        Some(Order::Chat(body)) => {
                            let room = self.deployment.room_jid();
                            self.xmpp.send(chat::outgoing_message(&room, &body, &self.nick));
                            continue;
                        }
                        // A second join while this meeting runs is refused by the provider.
                        Some(Order::Join { .. }) => continue,
                        None => None,
                    };
                    match cmd {
                        Some(CallCommand::SetMuted(muted)) => self.set_muted(muted),
                        Some(CallCommand::SelectInput(choice)) => {
                            off_worker(&self.devices, move |d| d.select_input(&choice)).await;
                        }
                        Some(CallCommand::SelectOutput(choice)) => {
                            off_worker(&self.devices, move |d| d.select_output(&choice)).await;
                        }
                        Some(CallCommand::SetMicSettings(settings)) => {
                            self.mic = settings;
                            self.devices.set_mic_settings(&settings);
                            if let Some(jingle) = &self.media {
                                jingle.session.set_mic_settings(
                                    crate::live_ports::calling_mic_settings(&settings),
                                );
                            }
                            let _ = self.events.send(CallEvent::MicSettings(settings));
                        }
                        Some(CallCommand::RefreshDevices) => {
                            let lists = off_worker(&self.devices, |d| d.list()).await;
                            let _ = self.events.send(CallEvent::Devices(lists));
                        }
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
    async fn request_conference(
        &mut self,
        options: &JitsiJoinOptions,
    ) -> Result<(), MeetingRefusal> {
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
                    .c(B::new("property")
                        .a("name", "rtcstatsEnabled")
                        .a("value", "false"))
                    .c(B::new("property")
                        .a("name", "visitors-version")
                        .a("value", "1")));
            self.xmpp.send(iq.s());
            let resp = loop {
                let e = self.xmpp.next().await.ok_or(MeetingRefusal::Unavailable)?;
                if e.name == "iq" && e.a("id") == id {
                    break e;
                }
            };
            if let Some(refusal) = classify_conference_reply(&resp) {
                return Err(refusal);
            }
            if resp.a("type") == "error" {
                return Err(MeetingRefusal::Unavailable);
            }
            if resp.child("conference").map(|c| c.a("ready")) == Some("true") {
                return Ok(());
            }
            tokio::time::sleep(options.focus_retry).await;
        }
        // Jicofo never got ready.
        Err(MeetingRefusal::Unavailable)
    }

    fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        if let Some(jingle) = &self.media {
            jingle.session.set_muted(muted);
        }
        self.xmpp.send(self.presence(None));
        let _ = self.events.send(CallEvent::Muted(muted));
    }

    /// The XMPP stream closed. Before media connected the meeting is unavailable natively.
    async fn closed(&mut self) {
        if !self.connected {
            return self.refuse(MeetingRefusal::Unavailable).await;
        }
        let _ = self.events.send(CallEvent::State(CallState::Ended));
    }

    /// Report why the meeting cannot run natively, then leave it.
    async fn refuse(&mut self, refusal: MeetingRefusal) {
        let _ = self.events.send(CallEvent::Refused(refusal));
        self.leave().await;
    }

    /// `session-terminate` to the focus, MUC unavailable, media closed, **Call** ended.
    async fn leave(&mut self) {
        for pump in self.pumps.drain(..) {
            pump.abort();
        }
        if let Some(jingle) = self.media.take() {
            self.xmpp.send(terminate(
                &jingle.focus,
                &jingle.sid,
                "success",
                "terminate-1",
            ));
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

    /// Apply a remote source change and renegotiate locally; nothing goes back to Jicofo.
    async fn update_sources(&mut self, change: impl FnOnce(&mut RemoteSdp) -> usize) {
        let Some(jingle) = self.media.as_mut() else {
            return;
        };
        if let Err(err) = jingle.session.update_remote(change).await {
            let _ = self.events.send(CallEvent::Notice(err));
        }
    }

    /// Another **Participant** joined, left or changed: the cockpit gets the new tiles, and a
    /// raised hand as a reaction.
    fn on_presence(&mut self, e: &Elem) {
        if self.roster.on_presence(e) {
            let _ = self.events.send(CallEvent::Media(self.roster.surface()));
            self.stop_video_of_gone();
            let _ = self
                .events
                .send(CallEvent::ParticipantMarks(self.roster.marks()));
        }
        for participant_id in self.roster.take_raised_hands() {
            let _ = self.events.send(CallEvent::Reactions {
                participant_id,
                reactions: vec![xbabel_core::CallReaction::RaisedHand],
            });
        }
    }

    /// A `groupchat` body from another **Participant** goes to the **MeetingChat**.
    fn on_message(&mut self, e: &Elem) {
        let room = self.deployment.room_jid();
        if let Some(line) = chat::incoming_line(e, &room, &self.roster, self.chat_seq) {
            self.chat_seq += 1;
            let _ = self.events.send(CallEvent::MeetingChat(line));
        }
    }

    /// Decoded pictures go to the cockpit under the **Participant** their m-line carries now.
    fn on_video(&mut self) {
        let Some(jingle) = &self.media else {
            return;
        };
        let mut frames = Vec::new();
        for (key, picture) in self.video.drain() {
            let video_frame::VideoKey::Person(mid) = key else {
                continue;
            };
            let Some(owner) = jingle.session.owner_of_mid(&mid) else {
                continue;
            };
            if let Some(previous) = self.video_owners.insert(mid, owner.clone())
                && previous != owner
            {
                let _ = self
                    .events
                    .send(CallEvent::VideoStopped(VideoKey::Participant(previous)));
            }
            frames.push((
                VideoKey::Participant(owner),
                VideoPicture {
                    width: picture.width,
                    height: picture.height,
                    bgra: picture.bgra.clone(),
                },
            ));
        }
        if !frames.is_empty() {
            let _ = self.events.send(CallEvent::VideoReady(frames));
        }
    }

    /// A **Participant** who left shows no video.
    fn stop_video_of_gone(&mut self) {
        let present = self.roster.endpoints();
        let mut gone: Vec<String> = self
            .video_owners
            .values()
            .filter(|owner| !present.contains(owner))
            .cloned()
            .collect();
        gone.sort_unstable();
        gone.dedup();
        self.video_owners.retain(|_, owner| present.contains(owner));
        for owner in gone {
            let _ = self
                .events
                .send(CallEvent::VideoStopped(VideoKey::Participant(owner)));
        }
    }

    fn on_media(&mut self, event: MediaEvent) -> Option<serde_json::Value> {
        match event {
            MediaEvent::BridgeOpen => {
                if let Some(jingle) = &self.media {
                    jingle
                        .session
                        .send_bridge(&colibri::receiver_video_constraints());
                }
                None
            }
            MediaEvent::BridgeMessage(text) => serde_json::from_str(&text).ok(),
            MediaEvent::VideoTrack { mid, track } => {
                let pump = spawn_video_pump(track, mid, self.video.clone(), self.counters.clone());
                self.pumps.push(pump);
                None
            }
        }
    }

    fn iq_result(&self, to: &str, id: &str) -> String {
        B::new("iq")
            .a("xmlns", ns::CLIENT)
            .a("type", "result")
            .a("to", to)
            .a("id", id)
            .s()
    }

    async fn on_iq(&mut self, e: &Elem) -> Flow {
        let ty = e.a("type");
        if ty == "result" && e.a("id") == ACCEPT_ID {
            self.connected = true;
            let _ = self.events.send(CallEvent::State(CallState::Connected));
        }
        if ty == "result" || ty == "error" {
            return Flow::Going;
        }
        let from = e.a("from").to_string();
        if let Some(q) = e.child_ns("query", ns::DISCO_INFO) {
            self.xmpp
                .send(disco_info_result(&from, e.a("id"), q.attr("node")));
            return Flow::Going;
        }
        self.xmpp.send(self.iq_result(&from, e.a("id")));
        let Some(jingle) = e.child_ns("jingle", ns::JINGLE) else {
            return Flow::Going;
        };
        let mut jingle = jingle.clone();
        expand_json_sources(&mut jingle);
        let from_focus = from == format!("{}/focus", self.deployment.room_jid());
        match (jingle.a("action"), from_focus) {
            ("session-initiate", true) => {
                // No answer means no media: the meeting opens in the MeetingStage instead.
                if self.accept(&from, &jingle).await.is_err() {
                    self.refuse(MeetingRefusal::Unavailable).await;
                    return Flow::Ended;
                }
            }
            // P2P is declined: media always runs through the JVB.
            ("session-initiate", false) => {
                self.xmpp
                    .send(terminate(&from, jingle.a("sid"), "decline", "decline-1"));
            }
            ("session-terminate", true) => {
                if let Some(media) = self.media.take() {
                    media.session.close().await;
                }
                // The session ended before media connected: unavailable natively.
                if self.connected {
                    self.leave().await;
                } else {
                    self.refuse(MeetingRefusal::Unavailable).await;
                }
                return Flow::Ended;
            }
            ("source-add", true) => self.update_sources(|r| r.add_from_jingle(&jingle)).await,
            ("source-remove", true) => self.update_sources(|r| r.remove_from_jingle(&jingle)).await,
            _ => {}
        }
        Flow::Going
    }

    /// Answer the focus offer on `libwebrtc` and send `session-accept`.
    async fn accept(&mut self, from: &str, jingle: &Elem) -> Result<(), String> {
        off_worker(&self.devices, |d| d.open()).await;
        let (session, local) = MediaSession::answer(
            jingle,
            self.audio_mode,
            self.muted,
            crate::live_ports::calling_mic_settings(&self.mic),
            self.media_tx.clone(),
        )
        .await?;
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
        Ok(())
    }
}
