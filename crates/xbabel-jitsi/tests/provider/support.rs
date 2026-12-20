//! Scripted XMPP server and a static `config.js` for the Jitsi Provider seam.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use std::sync::Mutex;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

use xbabel_core::{
    AccountId, AudioDevice, CallEvent, CallProvider, DeviceChoice, DeviceLists, MicSettings,
};
use xbabel_jitsi::{
    CallAudioDevices, ConfigSource, FrameLink, JitsiCallProvider, JitsiJoinOptions, JitsiPorts,
    XmppTransport,
};

const WAIT: Duration = Duration::from_secs(15);

/// `config.js` as docker-jitsi-meet serves it (assignment style, string concatenation).
pub const DOCKER_CONFIG_JS: &str = r#"
var config = {};
var subdir = '';
config.hosts = {};
config.hosts.domain = 'meet.jitsi';
config.hosts.muc = 'muc.' + subdir + 'meet.jitsi';
config.hosts.focus = 'focus.meet.jitsi';
config.bosh = 'https://meet.example/' + subdir + 'http-bind';
config.websocket = 'wss://meet.example/' + subdir + 'xmpp-websocket';
config.bridgeChannel = { preferSctp: true };
"#;

struct StaticConfig(Option<String>);

impl ConfigSource for StaticConfig {
    fn config_js(
        &self,
        _origin: String,
    ) -> Pin<Box<dyn Future<Output = Option<String>> + Send + '_>> {
        let body = self.0.clone();
        Box::pin(async move { body })
    }
}

/// Records each device switch as `input:<key>` or `output:<key>`, and where each call that may
/// build the shared `libwebrtc` factory ran: `<call>:worker` or `<call>:off-worker`.
struct RecordingDevices(Arc<Mutex<Vec<String>>>, Arc<Mutex<Vec<String>>>);

/// `true` on a Tokio worker: `Handle::block_on` refuses to run inside an async context, while a
/// `spawn_blocking` thread may block on the runtime.
fn on_tokio_worker() -> bool {
    std::panic::catch_unwind(|| tokio::runtime::Handle::current().block_on(async {})).is_err()
}

impl RecordingDevices {
    fn where_ran(&self, call: &str) {
        let place = if on_tokio_worker() {
            "worker"
        } else {
            "off-worker"
        };
        self.1.lock().unwrap().push(format!("{call}:{place}"));
    }

    fn record(&self, role: &str, choice: &DeviceChoice) -> bool {
        let key = match choice {
            DeviceChoice::SystemDefault => "default",
            DeviceChoice::Device(key) => key.as_str(),
        };
        self.0.lock().unwrap().push(format!("{role}:{key}"));
        true
    }
}

/// The computer's audio devices as the scripted platform lists them.
pub fn platform_devices() -> DeviceLists {
    let device = |key: &str, name: &str| AudioDevice {
        index: 0,
        key: key.into(),
        name: name.into(),
    };
    DeviceLists {
        inputs: vec![device("usb-mic", "USB Mic")],
        outputs: vec![device("headset", "Headset")],
    }
}

impl CallAudioDevices for RecordingDevices {
    fn open(&self) {
        self.where_ran("open");
    }
    fn list(&self) -> DeviceLists {
        self.where_ran("list");
        platform_devices()
    }
    fn select_input(&self, choice: &DeviceChoice) -> bool {
        self.where_ran("select_input");
        self.record("input", choice)
    }
    fn select_output(&self, choice: &DeviceChoice) -> bool {
        self.where_ran("select_output");
        self.record("output", choice)
    }
    fn set_mic_settings(&self, settings: &MicSettings) {
        self.0.lock().unwrap().push(format!(
            "mic:{:?}:{}",
            settings.noise_suppression, settings.music_mode
        ));
    }
}

/// Server end of one opened XMPP WebSocket.
pub struct ServerLink {
    pub url: String,
    to_client: mpsc::UnboundedSender<String>,
    from_client: mpsc::UnboundedReceiver<String>,
}

struct ScriptedTransport {
    opens: Arc<AtomicUsize>,
    links: mpsc::UnboundedSender<ServerLink>,
    /// `open` never finishes, like a server that accepts the TCP connection and goes quiet.
    hangs: bool,
}

impl XmppTransport for ScriptedTransport {
    fn open(
        &self,
        ws_url: String,
    ) -> Pin<Box<dyn Future<Output = Result<FrameLink, String>> + Send + '_>> {
        self.opens.fetch_add(1, Ordering::SeqCst);
        if self.hangs {
            return Box::pin(std::future::pending());
        }
        let (to_client, incoming) = mpsc::unbounded_channel();
        let (outgoing, from_client) = mpsc::unbounded_channel();
        let _ = self.links.send(ServerLink {
            url: ws_url,
            to_client,
            from_client,
        });
        Box::pin(async move { Ok(FrameLink { outgoing, incoming }) })
    }
}

/// The harness's open and login limit: short, so a timeout test stays fast.
pub const CONNECT_TIMEOUT: Duration = Duration::from_millis(300);

pub struct Harness {
    pub rt: Runtime,
    pub provider: JitsiCallProvider,
    devices: Arc<Mutex<Vec<String>>>,
    device_places: Arc<Mutex<Vec<String>>>,
    opens: Arc<AtomicUsize>,
    links: mpsc::UnboundedReceiver<ServerLink>,
}

impl Harness {
    pub fn new(config_js: Option<&str>) -> Harness {
        Self::with_transport(config_js, false)
    }

    /// A **Hub** whose XMPP WebSocket never opens.
    pub fn hanging_open(config_js: Option<&str>) -> Harness {
        Self::with_transport(config_js, true)
    }

    fn with_transport(config_js: Option<&str>, hangs: bool) -> Harness {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let opens = Arc::new(AtomicUsize::new(0));
        let (links_tx, links) = mpsc::unbounded_channel();
        let devices = Arc::new(Mutex::new(Vec::new()));
        let device_places = Arc::new(Mutex::new(Vec::new()));
        let ports = JitsiPorts {
            devices: Arc::new(RecordingDevices(devices.clone(), device_places.clone())),
            config: Arc::new(StaticConfig(config_js.map(String::from))),
            transport: Arc::new(ScriptedTransport {
                opens: opens.clone(),
                links: links_tx,
                hangs,
            }),
        };
        let options = JitsiJoinOptions {
            display_name: "Ada Hub".into(),
            audio: xbabel_jitsi::AudioMode::Silence,
            focus_retry: Duration::from_millis(10),
            connect_timeout: CONNECT_TIMEOUT,
        };
        let provider =
            JitsiCallProvider::start(AccountId("jitsi-test".into()), rt.handle(), ports, options);
        Harness {
            rt,
            provider,
            devices,
            device_places,
            opens,
            links,
        }
    }

    /// Wait until the device switches recorded so far match `expected`.
    pub fn devices_switched(&self, expected: &[&str]) -> bool {
        let start = Instant::now();
        while start.elapsed() < WAIT {
            if *self.devices.lock().unwrap() == expected {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        false
    }

    /// Where the last device port `call` that may build the shared factory ran:
    /// `worker` or `off-worker`.
    pub fn device_place(&self, call: &str) -> Option<String> {
        let places = self.device_places.lock().unwrap();
        places
            .iter()
            .rev()
            .find_map(|entry| entry.strip_prefix(&format!("{call}:")).map(String::from))
    }

    pub fn xmpp_opens(&self) -> usize {
        self.opens.load(Ordering::SeqCst)
    }

    /// Drain `CallEvent`s until one matches, and return everything drained.
    pub fn events_until(&mut self, done: impl Fn(&CallEvent) -> bool) -> Vec<CallEvent> {
        let start = Instant::now();
        let mut seen = vec![];
        while start.elapsed() < WAIT {
            let batch = self.provider.drain_call_events();
            let hit = batch.iter().any(&done);
            seen.extend(batch);
            if hit {
                return seen;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("no matching CallEvent within {WAIT:?}; saw {seen:?}");
    }
}

/// Bound JID the scripted server hands out; the endpoint id is its first 8 characters.
pub const BOUND_JID: &str = "5f3a9c1e-77aa-4b51-9d0e-2c4f8a6b1d23@meet.jitsi/xbabel";
pub const ENDPOINT: &str = "5f3a9c1e";
pub const ROOM_JID: &str = "xbabeltest@muc.meet.jitsi";
pub const MEETING_URL: &str = "https://meet.example/XbabelTest";

impl Harness {
    fn block_on<T>(&self, what: &str, fut: impl Future<Output = Option<T>>) -> T {
        self.rt
            .block_on(async { tokio::time::timeout(WAIT, fut).await })
            .unwrap_or_else(|_| panic!("timed out waiting for {what}"))
            .unwrap_or_else(|| panic!("channel closed waiting for {what}"))
    }

    /// The next XMPP WebSocket the provider opens.
    pub fn accept_link(&mut self) -> ServerLink {
        let links = &mut self.links;
        let rt = &self.rt;
        rt.block_on(async { tokio::time::timeout(WAIT, links.recv()).await })
            .expect("timed out waiting for an XMPP WebSocket")
            .expect("transport dropped")
    }
}

impl ServerLink {
    pub fn send(&self, xml: &str) {
        self.to_client.send(xml.to_string()).expect("client gone");
    }

    /// The next frame from the client whose element name is `name`; other frames are skipped.
    pub fn expect(&mut self, h: &Harness, name: &str) -> xbabel_jitsi::xml::Elem {
        self.expect_where(h, name, |_| true)
    }

    pub fn expect_where(
        &mut self,
        h: &Harness,
        what: &str,
        pred: impl Fn(&xbabel_jitsi::xml::Elem) -> bool,
    ) -> xbabel_jitsi::xml::Elem {
        let from_client = &mut self.from_client;
        h.block_on(what, async {
            while let Some(frame) = from_client.recv().await {
                let e = xbabel_jitsi::xml::Elem::parse(&frame).expect("client frame is XML");
                if e.name == what && pred(&e) {
                    return Some(e);
                }
            }
            None
        })
    }
}

const FRAMING_OPEN: &str = r#"<open xmlns="urn:ietf:params:xml:ns:xmpp-framing" from="meet.jitsi" id="s-1" version="1.0" xml:lang="en"/>"#;

impl ServerLink {
    /// SASL ANONYMOUS and resource bind, as Prosody answers them. Returns the bound JID.
    pub fn login(&mut self, h: &Harness) -> &'static str {
        let open = self.expect(h, "open");
        assert_eq!(open.a("to"), "meet.jitsi");
        self.send(FRAMING_OPEN);
        self.send(
            r#"<stream:features xmlns:stream="http://etherx.jabber.org/streams"><mechanisms xmlns="urn:ietf:params:xml:ns:xmpp-sasl"><mechanism>ANONYMOUS</mechanism></mechanisms></stream:features>"#,
        );
        let auth = self.expect(h, "auth");
        assert_eq!(auth.a("mechanism"), "ANONYMOUS");
        self.send(r#"<success xmlns="urn:ietf:params:xml:ns:xmpp-sasl"/>"#);
        self.expect(h, "open");
        self.send(FRAMING_OPEN);
        self.send(
            r#"<stream:features xmlns:stream="http://etherx.jabber.org/streams"><bind xmlns="urn:ietf:params:xml:ns:xmpp-bind"/><session xmlns="urn:ietf:params:xml:ns:xmpp-session"><optional/></session></stream:features>"#,
        );
        let bind = self.expect_where(h, "iq", |e| e.child("bind").is_some());
        self.send(&format!(
            r#"<iq xmlns="jabber:client" type="result" id="{}"><bind xmlns="urn:ietf:params:xml:ns:xmpp-bind"><jid>{BOUND_JID}</jid></bind></iq>"#,
            bind.a("id")
        ));
        BOUND_JID
    }

    /// The next conference request to Jicofo, answered with `ready`.
    pub fn conference(&mut self, h: &Harness, ready: bool) -> xbabel_jitsi::xml::Elem {
        let iq = self.expect_where(h, "iq", |e| e.child("conference").is_some());
        self.send(&format!(
            r#"<iq xmlns="jabber:client" type="result" from="focus.meet.jitsi" to="{BOUND_JID}" id="{}"><conference xmlns="http://jitsi.org/protocol/focus" room="{ROOM_JID}" ready="{ready}" focusjid="focus@auth.meet.jitsi"><property name="authentication" value="false"/></conference></iq>"#,
            iq.a("id")
        ));
        iq
    }
}

impl ServerLink {
    /// Log in and get the conference ready; returns the client's MUC join presence.
    pub fn up_to_muc_join(&mut self, h: &Harness) -> xbabel_jitsi::xml::Elem {
        self.login(h);
        self.conference(h, true);
        let presence = self.expect_where(h, "presence", |e| e.a("type").is_empty());
        self.send(&format!(
            r#"<presence xmlns="jabber:client" from="{ROOM_JID}/{ENDPOINT}" to="{BOUND_JID}"><x xmlns="http://jabber.org/protocol/muc#user"><item affiliation="none" role="participant"/><status code="110"/></x></presence>"#
        ));
        presence
    }
}

pub const SESSION_INITIATE: &str = include_str!("../fixtures/session-initiate.xml");

impl ServerLink {
    /// Replay Jicofo's `session-initiate`; returns the client's `session-accept` `<jingle>`.
    pub fn session_initiate(&mut self, h: &Harness) -> xbabel_jitsi::xml::Elem {
        self.send(SESSION_INITIATE);
        let ack = self.expect_where(h, "iq", |e| e.a("id") == "si-1");
        assert_eq!(ack.a("type"), "result");
        let accept = self.expect_where(h, "iq", |e| {
            e.child("jingle")
                .is_some_and(|j| j.a("action") == "session-accept")
        });
        assert_eq!(accept.a("to"), format!("{ROOM_JID}/focus"));
        accept.child("jingle").unwrap().clone()
    }
}

impl ServerLink {
    /// Join, accept the session and acknowledge the `session-accept` as Jicofo does.
    pub fn connected(&mut self, h: &mut Harness) -> xbabel_jitsi::xml::Elem {
        self.up_to_muc_join(h);
        self.send(SESSION_INITIATE);
        let accept = self.expect_where(h, "iq", |e| {
            e.child("jingle")
                .is_some_and(|j| j.a("action") == "session-accept")
        });
        self.send(&format!(
            r#"<iq xmlns="jabber:client" type="result" from="{ROOM_JID}/focus" to="{BOUND_JID}" id="{}"/>"#,
            accept.a("id")
        ));
        h.events_until(|e| matches!(e, CallEvent::State(xbabel_core::CallState::Connected)));
        accept
    }
}
