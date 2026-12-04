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
    if address.is_empty() {
        install_at_linux_hub_start(hub, PortalShortcutSession::missing());
        return;
    }
    if let Some(hotkeys) = open_portal(&address) {
        hub.attach_hotkeys(Box::new(hotkeys));
        let _ = hub.install_default_call_hotkeys();
        return;
    }
    install_at_linux_hub_start(hub, PortalShortcutSession::missing());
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

fn unix_bus_path(address: &str) -> Option<std::path::PathBuf> {
    let spec = address.split(',').next()?;
    let path = spec.strip_prefix("unix:path=")?;
    let path = dbus_unescape(path);
    if path.is_empty() {
        return None;
    }
    Some(std::path::PathBuf::from(path))
}

fn dbus_unescape(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let Ok(value) = u8::from_str_radix(&raw[index + 1..index + 3], 16)
        {
            out.push(value);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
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
    Some(format!("{uid:x}"))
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
    if code == 2 {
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

fn note_activation(message: &RawMessage) {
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

fn fields_for(
    destination: Option<&str>,
    path: &str,
    interface: &str,
    member: &str,
    signature: &str,
) -> Vec<u8> {
    let mut fields = Vec::new();
    if let Some(destination) = destination {
        push_field(&mut fields, 6, "s", |buf| push_str(buf, destination));
    }
    push_field(&mut fields, 1, "o", |buf| push_str(buf, path));
    push_field(&mut fields, 2, "s", |buf| push_str(buf, interface));
    push_field(&mut fields, 3, "s", |buf| push_str(buf, member));
    if !signature.is_empty() {
        push_field(&mut fields, 8, "g", |buf| push_sig(buf, signature));
    }
    fields
}

fn call_method(
    stream: &mut UnixStream,
    serial: &mut u32,
    fields: &[u8],
    body: &[u8],
) -> std::io::Result<RawMessage> {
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

fn next_serial(serial: &mut u32) -> u32 {
    let current = *serial;
    *serial = serial.wrapping_add(1);
    if *serial == 0 {
        *serial = 1;
    }
    current
}

fn write_message(
    stream: &mut UnixStream,
    kind: u8,
    serial: u32,
    fields: &[u8],
    body: &[u8],
) -> std::io::Result<()> {
    let mut out = vec![b'l', kind, 0, 1];
    out.extend_from_slice(&u32::try_from(body.len()).unwrap_or(0).to_le_bytes());
    out.extend_from_slice(&serial.to_le_bytes());
    out.extend_from_slice(&u32::try_from(fields.len()).unwrap_or(0).to_le_bytes());
    out.extend_from_slice(fields);
    while out.len() % 8 != 0 {
        out.push(0);
    }
    out.extend_from_slice(body);
    stream.write_all(&out)
}

struct RawMessage {
    kind: u8,
    reply_serial: Option<u32>,
    path: Option<String>,
    member: Option<String>,
    body: Vec<u8>,
}

fn read_message(stream: &mut UnixStream) -> std::io::Result<RawMessage> {
    let mut header = [0u8; 16];
    stream.read_exact(&mut header)?;
    if header[0] != b'l' {
        return Err(std::io::Error::other("dbus endian"));
    }
    let body_len = u32::from_le_bytes(header[4..8].try_into().unwrap_or([0; 4])) as usize;
    let fields_len = u32::from_le_bytes(header[12..16].try_into().unwrap_or([0; 4])) as usize;
    if body_len > 1_048_576 || fields_len > 65_536 {
        return Err(std::io::Error::other("dbus size"));
    }
    let mut fields = vec![0u8; fields_len];
    stream.read_exact(&mut fields)?;
    let pad = (8 - ((16 + fields_len) % 8)) % 8;
    if pad > 0 {
        let mut padding = vec![0u8; pad];
        stream.read_exact(&mut padding)?;
    }
    let mut body = vec![0u8; body_len];
    if body_len > 0 {
        stream.read_exact(&mut body)?;
    }
    let parsed = parse_fields(&fields);
    Ok(RawMessage {
        kind: header[1],
        reply_serial: parsed.reply_serial,
        path: parsed.path,
        member: parsed.member,
        body,
    })
}

struct ParsedFields {
    path: Option<String>,
    member: Option<String>,
    reply_serial: Option<u32>,
}

fn parse_fields(buf: &[u8]) -> ParsedFields {
    let mut parsed = ParsedFields {
        path: None,
        member: None,
        reply_serial: None,
    };
    let mut index = 0;
    while index < buf.len() {
        while index < buf.len() && index % 8 != 0 {
            index += 1;
        }
        if index >= buf.len() {
            break;
        }
        let code = buf[index];
        index += 1;
        let Some(sig_len) = buf.get(index).copied() else {
            break;
        };
        index += 1;
        if index + sig_len as usize >= buf.len() {
            break;
        }
        let sig = std::str::from_utf8(&buf[index..index + sig_len as usize]).unwrap_or("");
        index += sig_len as usize + 1;
        match sig {
            "s" | "o" => {
                let Some(value) = parse_string(buf, &mut index) else {
                    break;
                };
                match code {
                    1 => parsed.path = Some(value),
                    3 => parsed.member = Some(value),
                    _ => {}
                }
            }
            "g" => {
                let Some(len) = buf.get(index).copied() else {
                    break;
                };
                index += 1 + len as usize + 1;
            }
            "u" => {
                index = align_index(index, 4);
                let Some(bytes) = buf.get(index..index + 4) else {
                    break;
                };
                let value = u32::from_le_bytes(bytes.try_into().unwrap_or([0; 4]));
                index += 4;
                if code == 5 {
                    parsed.reply_serial = Some(value);
                }
            }
            _ => break,
        }
    }
    parsed
}

fn parse_string(buf: &[u8], index: &mut usize) -> Option<String> {
    *index = align_index(*index, 4);
    let bytes = buf.get(*index..*index + 4)?;
    let len = u32::from_le_bytes(bytes.try_into().ok()?) as usize;
    *index += 4;
    let text = buf.get(*index..*index + len)?;
    if buf.get(*index + len) != Some(&0) {
        return None;
    }
    *index += len + 1;
    String::from_utf8(text.to_vec()).ok()
}

fn body_u32(body: &[u8]) -> Option<u32> {
    let bytes = body.get(0..4)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

fn align_index(index: usize, alignment: usize) -> usize {
    index.div_ceil(alignment) * alignment
}

fn align_to(buf: &mut Vec<u8>, alignment: usize) {
    while !buf.len().is_multiple_of(alignment) {
        buf.push(0);
    }
}

fn push_str(buf: &mut Vec<u8>, value: &str) {
    let len = u32::try_from(value.len()).unwrap_or(0);
    align_to(buf, 4);
    buf.extend_from_slice(&len.to_le_bytes());
    buf.extend_from_slice(value.as_bytes());
    buf.push(0);
}

fn push_sig(buf: &mut Vec<u8>, value: &str) {
    buf.push(u8::try_from(value.len()).unwrap_or(0));
    buf.extend_from_slice(value.as_bytes());
    buf.push(0);
}

fn push_field(buf: &mut Vec<u8>, code: u8, signature: &str, value: impl FnOnce(&mut Vec<u8>)) {
    align_to(buf, 8);
    buf.push(code);
    push_sig(buf, signature);
    value(buf);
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

fn begin_array(buf: &mut Vec<u8>, element_align: usize) -> (usize, usize) {
    align_to(buf, 4);
    let len_at = buf.len();
    buf.extend_from_slice(&0u32.to_le_bytes());
    align_to(buf, element_align);
    (len_at, buf.len())
}

fn end_array(buf: &mut [u8], len_at: usize, start: usize) {
    let len = u32::try_from(buf.len() - start).unwrap_or(0);
    buf[len_at..len_at + 4].copy_from_slice(&len.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::install_at_linux_hub_start;
    use crate::controller::HubController;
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
}
