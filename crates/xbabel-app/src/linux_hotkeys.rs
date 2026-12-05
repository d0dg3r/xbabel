//! Linux GlobalShortcuts portal installed when the Hub starts.
//!
//! A missing `DBUS_SESSION_BUS_ADDRESS` returns before any socket is opened.
//! Headless tests clear that variable and never open a portal.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

#[cfg(test)]
use std::sync::Arc;

use crate::controller::HubController;
use crate::linux_dbus::{
    DbusMessage, align_to, begin_array, body_u32, end_array, fields_for, next_serial, parse_string,
    push_sig, push_str, read_message, unix_bus_path, write_message,
};
use xbabel_core::{HotkeyBinding, HotkeyId, Hotkeys, ProviderError};

#[cfg(test)]
#[derive(Clone, Default)]
pub struct RecordingPortalShortcuts {
    inner: Arc<Mutex<Vec<HotkeyBinding>>>,
}

#[cfg(test)]
impl RecordingPortalShortcuts {
    pub fn session(&self) -> PortalShortcutSession {
        PortalShortcutSession::Recording(Arc::clone(&self.inner))
    }

    pub fn bindings(&self) -> Vec<HotkeyBinding> {
        self.inner.lock().expect("portal shortcuts").clone()
    }
}

pub enum PortalShortcutSession {
    Missing,
    #[cfg(test)]
    Recording(Arc<Mutex<Vec<HotkeyBinding>>>),
}

impl PortalShortcutSession {
    /// No portal. The Hub start does not bind a shortcut surface.
    pub fn missing() -> Self {
        Self::Missing
    }
}

/// Linux Hub start: bind the stored Mute, Answer, and Hangup chords.
/// A missing portal leaves the shortcut surface unset.
pub fn install_at_linux_hub_start(hub: &mut HubController, session: PortalShortcutSession) {
    match session {
        PortalShortcutSession::Missing => {
            let _ = hub;
        }
        #[cfg(test)]
        PortalShortcutSession::Recording(inner) => {
            hub.attach_hotkeys(Box::new(PortalBoundShortcuts { inner }));
            let _ = hub.install_default_call_hotkeys();
        }
    }
}

#[cfg(test)]
struct PortalBoundShortcuts {
    inner: Arc<Mutex<Vec<HotkeyBinding>>>,
}

#[cfg(test)]
impl Hotkeys for PortalBoundShortcuts {
    fn bind(&mut self, binding: HotkeyBinding) -> Result<(), ProviderError> {
        if binding.chord.eq_ignore_ascii_case("Ctrl+K") {
            return Err(ProviderError::new(
                "Ctrl+K ist für die Command Palette reserviert",
            ));
        }
        self.inner.lock().expect("portal shortcuts").push(binding);
        Ok(())
    }

    fn note_fired(&mut self, _id: HotkeyId) {}
}

const PORTAL_DEST: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const PORTAL_IFACE: &str = "org.freedesktop.portal.GlobalShortcuts";

fn pending_presses() -> &'static Mutex<Vec<HotkeyId>> {
    static PENDING: Mutex<Vec<HotkeyId>> = Mutex::new(Vec::new());
    &PENDING
}

/// Shortcut presses waiting for the Hub poll. Empty when no portal is connected.
pub fn take_portal_shortcut_presses() -> Vec<HotkeyId> {
    std::mem::take(&mut pending_presses().lock().expect("shortcuts"))
}

/// Linux Hub start from the process environment.
///
/// No `DBUS_SESSION_BUS_ADDRESS` means no socket and no portal. A refused portal
/// leaves the shortcut surface unset, so the Hub still reports the shortcut-missing sentence.
pub fn install_from_session_environment(hub: &mut HubController) {
    let address = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_default();
    install_from_bus_address(hub, &address);
}

/// Bind shortcuts on one bus address. An empty address is a missing portal.
pub fn install_from_bus_address(hub: &mut HubController, address: &str) {
    if address.is_empty() {
        install_at_linux_hub_start(hub, PortalShortcutSession::missing());
        return;
    }
    if let Some(hotkeys) = open_portal(address) {
        hub.attach_hotkeys(Box::new(hotkeys));
        let _ = hub.install_default_call_hotkeys();
        apply_portal_grant(hub);
        return;
    }
    install_at_linux_hub_start(hub, PortalShortcutSession::missing());
}

fn portal_grant_denied() -> &'static std::sync::atomic::AtomicBool {
    static DENIED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    &DENIED
}

fn note_portal_grant_denied() {
    portal_grant_denied().store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Drop the shortcut surface after a denied or cancelled BindShortcuts grant.
pub fn apply_portal_grant(hub: &mut HubController) {
    if portal_grant_denied().swap(false, std::sync::atomic::Ordering::SeqCst) {
        hub.detach_hotkeys();
    }
}

struct PortalHotkeys {
    to_portal: Sender<HotkeyBinding>,
}

impl Hotkeys for PortalHotkeys {
    fn bind(&mut self, binding: HotkeyBinding) -> Result<(), ProviderError> {
        if binding.chord.eq_ignore_ascii_case("Ctrl+K") {
            return Err(ProviderError::new(
                "Ctrl+K ist für die Command Palette reserviert",
            ));
        }
        self.to_portal
            .send(binding)
            .map_err(|_| ProviderError::new("portal"))
    }

    fn note_fired(&mut self, _id: HotkeyId) {}
}

fn open_portal(address: &str) -> Option<PortalHotkeys> {
    let mut stream = connect_bus(address)?;
    authenticate(&mut stream).ok()?;
    let mut serial = 1u32;
    hello_name(&mut stream, &mut serial).ok()?;
    add_match(
        &mut stream,
        &mut serial,
        "type='signal',interface='org.freedesktop.portal.Request',member='Response'",
    )
    .ok()?;
    add_match(
        &mut stream,
        &mut serial,
        "type='signal',interface='org.freedesktop.portal.GlobalShortcuts',member='Activated'",
    )
    .ok()?;
    let session_path = create_session(&mut stream, &mut serial)?;
    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("xbabel-global-shortcuts".into())
        .spawn(move || portal_bind_and_listen(stream, serial, session_path, rx))
        .is_ok();
    if !spawned {
        return None;
    }
    Some(PortalHotkeys { to_portal: tx })
}

fn portal_bind_and_listen(
    mut stream: UnixStream,
    mut serial: u32,
    session_path: String,
    incoming: Receiver<HotkeyBinding>,
) {
    let _ = stream.set_read_timeout(None);
    let mut chords = Vec::new();
    while chords.len() < 3 {
        match incoming.recv() {
            Ok(binding) => chords.push(binding),
            Err(_) => return,
        }
    }
    if bind_shortcuts(&mut stream, &mut serial, &session_path, &chords).is_err() {
        note_portal_grant_denied();
        return;
    }
    while let Ok(message) = read_message(&mut stream) {
        note_activation(&message);
    }
}

fn connect_bus(address: &str) -> Option<UnixStream> {
    let path = unix_bus_path(address)?;
    let stream = UnixStream::connect(path).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .ok()?;
    Some(stream)
}

fn uid_hex() -> Option<String> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let uid = status.lines().find_map(|line| {
        line.strip_prefix("Uid:")?
            .split_whitespace()
            .next()?
            .parse::<u32>()
            .ok()
    })?;
    Some(crate::linux_dbus::external_uid_token(uid))
}

fn authenticate(stream: &mut UnixStream) -> std::io::Result<()> {
    let uid = uid_hex().ok_or_else(|| std::io::Error::other("uid"))?;
    stream.write_all(format!("\0AUTH EXTERNAL {uid}\r\n").as_bytes())?;
    let mut line = read_auth_line(stream)?;
    if line.starts_with("DATA") {
        stream.write_all(b"DATA\r\n")?;
        line = read_auth_line(stream)?;
    }
    if !line.starts_with("OK") {
        return Err(std::io::Error::other("dbus auth"));
    }
    stream.write_all(b"BEGIN\r\n")?;
    Ok(())
}

fn read_auth_line(stream: &mut UnixStream) -> std::io::Result<String> {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    while buf.len() < 512 {
        stream.read_exact(&mut byte)?;
        buf.push(byte[0]);
        if byte[0] == b'\n' {
            break;
        }
    }
    Ok(String::from_utf8_lossy(&buf)
        .trim_end_matches(['\r', '\n'])
        .to_string())
}

fn hello_name(stream: &mut UnixStream, serial: &mut u32) -> std::io::Result<String> {
    let fields = fields_for(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "Hello",
        "",
    );
    let reply = call_method(stream, serial, &fields, &[])?;
    let mut index = 0;
    parse_string(&reply.body, &mut index).ok_or_else(|| std::io::Error::other("hello"))
}

fn add_match(stream: &mut UnixStream, serial: &mut u32, rule: &str) -> std::io::Result<()> {
    let fields = fields_for(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "AddMatch",
        "s",
    );
    let mut body = Vec::new();
    push_str(&mut body, rule);
    call_method(stream, serial, &fields, &body)?;
    Ok(())
}

fn create_session(stream: &mut UnixStream, serial: &mut u32) -> Option<String> {
    let fields = fields_for(
        Some(PORTAL_DEST),
        PORTAL_PATH,
        PORTAL_IFACE,
        "CreateSession",
        "a{sv}",
    );
    let mut body = Vec::new();
    push_dict(
        &mut body,
        &[
            ("handle_token", "xbabel_create"),
            ("session_handle_token", "xbabel_session"),
        ],
    );
    let reply = call_method(stream, serial, &fields, &body).ok()?;
    let mut index = 0;
    let request_path = parse_string(&reply.body, &mut index)?;
    let (code, results) = wait_for_response(stream, &request_path)?;
    if code != 0 {
        return None;
    }
    session_handle_from(&results)
}

fn bind_shortcuts(
    stream: &mut UnixStream,
    serial: &mut u32,
    session_path: &str,
    chords: &[HotkeyBinding],
) -> std::io::Result<()> {
    let fields = fields_for(
        Some(PORTAL_DEST),
        PORTAL_PATH,
        PORTAL_IFACE,
        "BindShortcuts",
        "oa(sa{sv})sa{sv}",
    );
    let mut body = Vec::new();
    push_str(&mut body, session_path);
    let (len_at, start) = begin_array(&mut body, 8);
    for binding in chords {
        if binding.chord.eq_ignore_ascii_case("Ctrl+K") {
            continue;
        }
        let (id, description) = shortcut_parts(binding.id);
        align_to(&mut body, 8);
        push_str(&mut body, id);
        push_dict(
            &mut body,
            &[
                ("description", description),
                ("preferred_trigger", &portal_trigger(&binding.chord)),
            ],
        );
    }
    end_array(&mut body, len_at, start);
    push_str(&mut body, "");
    push_dict(&mut body, &[("handle_token", "xbabel_bind")]);
    let reply = call_method(stream, serial, &fields, &body)?;
    let mut index = 0;
    let Some(request_path) = parse_string(&reply.body, &mut index) else {
        return Err(std::io::Error::other("portal request"));
    };
    let Some((code, _)) = wait_for_response(stream, &request_path) else {
        return Err(std::io::Error::other("portal response"));
    };
    if code != 0 {
        return Err(std::io::Error::other("portal bind"));
    }
    Ok(())
}

fn shortcut_parts(id: HotkeyId) -> (&'static str, &'static str) {
    match id {
        HotkeyId::Mute => ("mute", "Mute"),
        HotkeyId::Answer => ("answer", "Answer"),
        HotkeyId::Hangup => ("hangup", "Hangup"),
    }
}

/// XDG shortcuts trigger. `AudioMute` is the media key `XF86AudioMute`.
/// `Super+Shift+A` is `LOGO+SHIFT+a`. `Ctrl+K` is never passed here.
fn portal_trigger(chord: &str) -> String {
    if chord.eq_ignore_ascii_case("AudioMute") {
        return "XF86AudioMute".to_string();
    }
    let mut modifiers = Vec::new();
    let mut key = String::new();
    for piece in chord.split('+') {
        if piece.is_empty() {
            continue;
        }
        match piece.to_ascii_lowercase().as_str() {
            "super" | "meta" | "logo" => modifiers.push("LOGO"),
            "shift" => modifiers.push("SHIFT"),
            "ctrl" | "control" => modifiers.push("CTRL"),
            "alt" => modifiers.push("ALT"),
            _ => {
                key = if piece.chars().count() == 1 {
                    piece.to_ascii_lowercase()
                } else {
                    piece.to_string()
                };
            }
        }
    }
    if key.is_empty() {
        return chord.to_string();
    }
    let mut trigger = modifiers.join("+");
    if !trigger.is_empty() {
        trigger.push('+');
    }
    trigger.push_str(&key);
    trigger
}

fn session_handle_from(body: &[u8]) -> Option<String> {
    const PREFIX: &[u8] = b"/org/freedesktop/portal/desktop/session/";
    let pos = body
        .windows(PREFIX.len())
        .position(|window| window == PREFIX)?;
    let end = body[pos..].iter().position(|byte| *byte == 0)?;
    let text = std::str::from_utf8(&body[pos..pos + end]).ok()?;
    Some(text.to_string())
}

fn wait_for_response(stream: &mut UnixStream, request_path: &str) -> Option<(u32, Vec<u8>)> {
    loop {
        let message = read_message(stream).ok()?;
        note_activation(&message);
        if message.kind == 4
            && message.member.as_deref() == Some("Response")
            && message.path.as_deref() == Some(request_path)
        {
            let code = body_u32(&message.body).unwrap_or(2);
            return Some((code, message.body));
        }
    }
}

fn note_activation(message: &DbusMessage) {
    if message.kind == 4
        && message.member.as_deref() == Some("Activated")
        && let Some(id) = activated_id(&message.body)
    {
        pending_presses().lock().expect("shortcuts").push(id);
    }
}

fn activated_id(body: &[u8]) -> Option<HotkeyId> {
    let mut index = 0;
    let _session = parse_string(body, &mut index)?;
    let id = parse_string(body, &mut index)?;
    match id.as_str() {
        "mute" => Some(HotkeyId::Mute),
        "answer" => Some(HotkeyId::Answer),
        "hangup" => Some(HotkeyId::Hangup),
        _ => None,
    }
}

fn call_method(
    stream: &mut UnixStream,
    serial: &mut u32,
    fields: &[u8],
    body: &[u8],
) -> std::io::Result<DbusMessage> {
    let sent = next_serial(serial);
    write_message(stream, 1, sent, fields, body)?;
    loop {
        let message = read_message(stream)?;
        note_activation(&message);
        if message.reply_serial == Some(sent) {
            if message.kind == 3 {
                return Err(std::io::Error::other("dbus error"));
            }
            return Ok(message);
        }
    }
}

fn push_dict(buf: &mut Vec<u8>, entries: &[(&str, &str)]) {
    let (len_at, start) = begin_array(buf, 8);
    for (key, value) in entries {
        align_to(buf, 8);
        push_str(buf, key);
        push_sig(buf, "s");
        push_str(buf, value);
    }
    end_array(buf, len_at, start);
}

#[cfg(test)]
mod tests {
    use super::install_at_linux_hub_start;
    use crate::controller::HubController;
    use crate::linux_dbus::push_field;
    use std::io::Write;
    use std::os::unix::net::{UnixListener, UnixStream};
    use xbabel_core::{HotkeyBinding, HotkeyId};
    use xbabel_store::{HubConfig, SqliteHubStore};

    #[test]
    fn linux_hub_start_binds_stored_mute_answer_and_hangup_without_ctrl_k() {
        let portal = super::RecordingPortalShortcuts::default();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        install_at_linux_hub_start(&mut hub, portal.session());
        assert_eq!(
            portal.bindings(),
            vec![
                HotkeyBinding {
                    id: HotkeyId::Mute,
                    chord: "AudioMute".into(),
                },
                HotkeyBinding {
                    id: HotkeyId::Answer,
                    chord: "Super+Shift+A".into(),
                },
                HotkeyBinding {
                    id: HotkeyId::Hangup,
                    chord: "Super+Shift+H".into(),
                },
            ]
        );
    }

    #[test]
    fn hub_without_a_portal_reports_the_shortcut_missing_sentence_and_still_places_a_call() {
        use xbabel_core::{CallState, RecordingHotkeys};

        let (mut hub, endpoint_id, _account_id) = sip_hub();
        install_at_linux_hub_start(&mut hub, super::PortalShortcutSession::missing());
        let missing = hub
            .install_default_call_hotkeys()
            .expect_err("no shortcut surface");
        assert_eq!(missing.message, "Keine Hotkey-Oberfläche gebunden");
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );

        let keys = RecordingHotkeys::default();
        hub.attach_hotkeys(Box::new(keys.clone()));
        hub.install_default_call_hotkeys()
            .expect("recording double");
        assert_eq!(
            keys.bindings(),
            vec![
                HotkeyBinding {
                    id: HotkeyId::Mute,
                    chord: "AudioMute".into(),
                },
                HotkeyBinding {
                    id: HotkeyId::Answer,
                    chord: "Super+Shift+A".into(),
                },
                HotkeyBinding {
                    id: HotkeyId::Hangup,
                    chord: "Super+Shift+H".into(),
                },
            ]
        );
    }

    #[test]
    fn headless_hub_reports_the_missing_portal_sentence_without_opening_a_portal() {
        let _session_bus = crate::linux_tray::lock_session_bus_address();
        let _bus = SessionBusAddressGuard::clear();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        super::install_from_session_environment(&mut hub);
        let missing = hub
            .install_default_call_hotkeys()
            .expect_err("no shortcut surface");
        assert_eq!(missing.message, "Keine Hotkey-Oberfläche gebunden");
    }

    struct SessionBusAddressGuard {
        previous: Option<String>,
    }

    impl SessionBusAddressGuard {
        fn clear() -> Self {
            let previous = std::env::var("DBUS_SESSION_BUS_ADDRESS").ok();
            // SAFETY: this test restores the variable when the guard drops.
            unsafe { std::env::remove_var("DBUS_SESSION_BUS_ADDRESS") };
            Self { previous }
        }
    }

    impl Drop for SessionBusAddressGuard {
        fn drop(&mut self) {
            // SAFETY: this test owns the variable until the guard drops.
            unsafe {
                match self.previous.take() {
                    Some(value) => std::env::set_var("DBUS_SESSION_BUS_ADDRESS", value),
                    None => std::env::remove_var("DBUS_SESSION_BUS_ADDRESS"),
                }
            }
        }
    }

    fn sip_hub() -> (HubController, String, xbabel_core::AccountId) {
        use xbabel_core::{ContextKind, SipTransport};
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");
        let account_id = hub.config().sip_endpoints[0].account_id.clone();
        (hub, endpoint_id, account_id)
    }

    #[test]
    fn a_denied_or_cancelled_portal_grant_reports_the_missing_shortcut_sentence_and_still_places_a_call()
     {
        use std::time::{Duration, Instant};
        use xbabel_core::{CallState, InterfaceLanguage};

        for code in [1u32, 2] {
            let dir = tempfile::tempdir().expect("portal dir");
            let path = dir.path().join("bus");
            let listener = UnixListener::bind(&path).expect("portal socket");
            let address = format!("unix:path={}", path.display());
            let (done_tx, done_rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || serve_bind_response(listener, code, done_tx));

            let (mut hub, endpoint_id, _account_id) = sip_hub();
            super::install_from_bus_address(&mut hub, &address);
            assert_eq!(
                done_rx.recv_timeout(Duration::from_secs(2)),
                Ok(code),
                "BindShortcuts response {code}"
            );
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                super::apply_portal_grant(&mut hub);
                if hub.install_default_call_hotkeys().is_err() {
                    break;
                }
                assert!(
                    Instant::now() < deadline,
                    "shortcut surface stayed bound after BindShortcuts {code}"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            let missing = hub
                .install_default_call_hotkeys()
                .expect_err("no shortcut surface");
            assert_eq!(missing.message, "Keine Hotkey-Oberfläche gebunden");
            hub.set_interface_language(InterfaceLanguage::English)
                .expect("english");
            let missing = hub
                .install_default_call_hotkeys()
                .expect_err("no shortcut surface");
            assert_eq!(missing.message, "No hotkey surface is bound");
            hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
                .expect("place");
            assert_eq!(
                hub.call_banner().map(|banner| banner.state),
                Some(CallState::Connected)
            );
        }
    }

    fn serve_bind_response(listener: UnixListener, code: u32, done: std::sync::mpsc::Sender<u32>) {
        let mut stream = listener.accept().expect("portal accept").0;
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(2)))
            .expect("timeout");
        let auth = super::read_auth_line(&mut stream).expect("auth");
        assert!(auth.contains("AUTH"), "{auth}");
        stream.write_all(b"OK\r\n").expect("ok");
        let begin = super::read_auth_line(&mut stream).expect("begin");
        assert!(begin.contains("BEGIN"), "{begin}");
        let mut serial = 1u32;
        loop {
            let message = super::read_message(&mut stream).expect("dbus");
            let member = message.member.clone().unwrap_or_default();
            match member.as_str() {
                "Hello" => reply_string(&mut stream, &mut serial, message.serial, ":1.42"),
                "AddMatch" => reply_empty(&mut stream, &mut serial, message.serial),
                "CreateSession" => {
                    let path = "/org/freedesktop/portal/desktop/request/1/xbabel_create";
                    reply_string(&mut stream, &mut serial, message.serial, path);
                    signal_response(
                        &mut stream,
                        &mut serial,
                        path,
                        0,
                        "/org/freedesktop/portal/desktop/session/xbabel_session",
                    );
                }
                "BindShortcuts" => {
                    let path = "/org/freedesktop/portal/desktop/request/1/xbabel_bind";
                    reply_string(&mut stream, &mut serial, message.serial, path);
                    signal_response(&mut stream, &mut serial, path, code, "");
                    let _ = done.send(code);
                    return;
                }
                _ => {}
            }
        }
    }

    fn reply_string(stream: &mut UnixStream, serial: &mut u32, reply_to: u32, value: &str) {
        let mut fields = Vec::new();
        push_field(&mut fields, 5, "u", |buf| push_u32(buf, reply_to));
        push_field(&mut fields, 8, "g", |buf| super::push_sig(buf, "s"));
        let mut body = Vec::new();
        super::push_str(&mut body, value);
        super::write_message(stream, 2, super::next_serial(serial), &fields, &body)
            .expect("method return");
    }

    fn reply_empty(stream: &mut UnixStream, serial: &mut u32, reply_to: u32) {
        let mut fields = Vec::new();
        push_field(&mut fields, 5, "u", |buf| push_u32(buf, reply_to));
        super::write_message(stream, 2, super::next_serial(serial), &fields, &[])
            .expect("empty return");
    }

    fn signal_response(
        stream: &mut UnixStream,
        serial: &mut u32,
        path: &str,
        code: u32,
        extra: &str,
    ) {
        let fields = super::fields_for(
            None,
            path,
            "org.freedesktop.portal.Request",
            "Response",
            "ua{sv}",
        );
        let mut body = Vec::new();
        push_u32(&mut body, code);
        if !extra.is_empty() {
            super::push_str(&mut body, extra);
        }
        super::write_message(stream, 4, super::next_serial(serial), &fields, &body)
            .expect("response signal");
    }

    fn push_u32(buf: &mut Vec<u8>, value: u32) {
        super::align_to(buf, 4);
        buf.extend_from_slice(&value.to_le_bytes());
    }
}
