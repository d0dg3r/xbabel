//! Linux StatusNotifier tray installed when the Hub starts.
//!
//! A missing `DBUS_SESSION_BUS_ADDRESS` returns before any socket is opened.
//! Headless tests clear that variable and never open a session bus.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::controller::HubController;
use xbabel_core::{Tray, TrayAction, TrayState};

const STATUS_NOTIFIER_ID: &str = "xbabel";
const ITEM_PATH: &str = "/StatusNotifierItem";
const ITEM_INTERFACE: &str = "org.kde.StatusNotifierItem";
const WATCHER_NAME: &str = "org.kde.StatusNotifierWatcher";
const WATCHER_PATH: &str = "/StatusNotifierWatcher";

fn pending_actions() -> &'static Mutex<Vec<TrayAction>> {
    static PENDING: Mutex<Vec<TrayAction>> = Mutex::new(Vec::new());
    &PENDING
}

/// Tray clicks waiting for the Hub poll. Empty when no StatusNotifier is connected.
pub fn take_status_notifier_actions() -> Vec<TrayAction> {
    std::mem::take(&mut pending_actions().lock().expect("tray actions"))
}

#[cfg(test)]
#[derive(Clone, Default)]
pub struct RecordingStatusNotifier {
    inner: Arc<Mutex<StatusNotifierItem>>,
}

#[derive(Default)]
pub(crate) struct StatusNotifierItem {
    id: String,
    status: String,
}

#[cfg(test)]
impl RecordingStatusNotifier {
    pub fn session(&self) -> StatusNotifierSession {
        StatusNotifierSession::Recording(Arc::clone(&self.inner))
    }

    pub fn item_id(&self) -> String {
        self.inner.lock().expect("notifier").id.clone()
    }

    pub fn status(&self) -> String {
        self.inner.lock().expect("notifier").status.clone()
    }
}

pub enum StatusNotifierSession {
    Missing,
    #[cfg(test)]
    Recording(Arc<Mutex<StatusNotifierItem>>),
}

impl StatusNotifierSession {
    /// No session bus. The Hub start does not register a StatusNotifier item.
    pub fn missing() -> Self {
        Self::Missing
    }
}

/// Linux Hub start: register a StatusNotifier item and push the current Hub tray state.
/// A missing session bus leaves the tray unset.
pub fn install_at_linux_hub_start(hub: &mut HubController, session: StatusNotifierSession) {
    #[cfg(test)]
    if let StatusNotifierSession::Recording(inner) = session {
        inner.lock().expect("notifier").id = STATUS_NOTIFIER_ID.to_string();
        hub.attach_tray(Box::new(StatusNotifierTray { inner, poke: None }));
        hub.sync_tray();
    }
    #[cfg(not(test))]
    {
        let _ = hub;
        let _ = session;
    }
}

/// Linux Hub start from the process environment.
///
/// No `DBUS_SESSION_BUS_ADDRESS` means no socket. A refused watcher leaves the tray unset,
/// so the Hub still reports the tray-missing sentence.
pub fn install_from_session_environment(hub: &mut HubController) {
    let address = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_default();
    if address.is_empty() {
        install_at_linux_hub_start(hub, StatusNotifierSession::missing());
        return;
    }
    if let Some(tray) = connect_status_notifier(&address) {
        hub.attach_tray(Box::new(tray));
        hub.sync_tray();
        return;
    }
    install_at_linux_hub_start(hub, StatusNotifierSession::missing());
}

struct StatusNotifierTray {
    inner: Arc<Mutex<StatusNotifierItem>>,
    poke: Option<Sender<()>>,
}

impl Tray for StatusNotifierTray {
    fn set_state(&mut self, state: TrayState) {
        let status = match state {
            TrayState::Idle => "Passive",
            TrayState::Ringing => "NeedsAttention",
            TrayState::InCall => "Active",
        };
        self.inner.lock().expect("notifier").status = status.to_string();
        if let Some(poke) = &self.poke {
            let _ = poke.send(());
        }
    }

    fn note_action(&mut self, _action: TrayAction) {}
}

fn status_notifier_name() -> String {
    format!("org.kde.StatusNotifierItem.xbabel.{}", std::process::id())
}

fn connect_status_notifier(address: &str) -> Option<StatusNotifierTray> {
    let path = unix_bus_path(address)?;
    let mut stream = UnixStream::connect(path).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .ok()?;
    authenticate(&mut stream).ok()?;
    let mut serial = 1u32;
    hello(&mut stream, &mut serial).ok()?;
    let name = status_notifier_name();
    request_name(&mut stream, &mut serial, &name).ok()?;
    let inner = Arc::new(Mutex::new(StatusNotifierItem {
        id: STATUS_NOTIFIER_ID.to_string(),
        status: "Passive".to_string(),
    }));
    let (poke_tx, poke_rx) = mpsc::channel();
    let (ready_tx, ready_rx) = mpsc::channel();
    let shared = Arc::clone(&inner);
    let spawned = std::thread::Builder::new()
        .name("xbabel-status-notifier".into())
        .spawn(move || {
            let registered = register_item(&mut stream, &mut serial, &name).is_ok();
            let _ = ready_tx.send(registered);
            if registered {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
                serve(stream, serial, poke_rx, shared);
            }
        })
        .is_ok();
    if !spawned {
        return None;
    }
    if ready_rx.recv_timeout(Duration::from_secs(2)) != Ok(true) {
        return None;
    }
    Some(StatusNotifierTray {
        inner,
        poke: Some(poke_tx),
    })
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

fn hello(stream: &mut UnixStream, serial: &mut u32) -> std::io::Result<()> {
    let fields = fields_for(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "Hello",
        "",
    );
    call_method(stream, serial, &fields, &[])?;
    Ok(())
}

fn request_name(stream: &mut UnixStream, serial: &mut u32, name: &str) -> std::io::Result<()> {
    let fields = fields_for(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "RequestName",
        "su",
    );
    let mut body = Vec::new();
    push_str(&mut body, name);
    push_u32(&mut body, 4);
    let reply = call_method(stream, serial, &fields, &body)?;
    let code = body_u32(&reply.body).ok_or_else(|| std::io::Error::other("name"))?;
    if code == 1 || code == 4 {
        Ok(())
    } else {
        Err(std::io::Error::other("name"))
    }
}

fn register_item(stream: &mut UnixStream, serial: &mut u32, name: &str) -> std::io::Result<()> {
    let fields = fields_for(
        Some(WATCHER_NAME),
        WATCHER_PATH,
        WATCHER_NAME,
        "RegisterStatusNotifierItem",
        "s",
    );
    let mut body = Vec::new();
    push_str(&mut body, name);
    call_method(stream, serial, &fields, &body)?;
    let _ = write_message(
        stream,
        4,
        next_serial(serial),
        &signal_fields("NewStatus", "s"),
        &{
            let mut body = Vec::new();
            push_str(&mut body, "Passive");
            body
        },
    );
    Ok(())
}

fn serve(
    mut stream: UnixStream,
    mut serial: u32,
    poke: Receiver<()>,
    shared: Arc<Mutex<StatusNotifierItem>>,
) {
    loop {
        while poke.try_recv().is_ok() {
            let status = shared.lock().expect("notifier").status.clone();
            let _ = publish_status(&mut stream, &mut serial, &status);
        }
        match read_message(&mut stream) {
            Ok(message) if message.kind == 1 => {
                let _ = reply_to_call(&mut stream, &mut serial, &message, &shared);
            }
            Ok(_) => {}
            Err(error)
                if error.kind() == std::io::ErrorKind::TimedOut
                    || error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(_) => break,
        }
    }
}

fn publish_status(stream: &mut UnixStream, serial: &mut u32, status: &str) -> std::io::Result<()> {
    let mut body = Vec::new();
    push_str(&mut body, status);
    write_message(
        stream,
        4,
        next_serial(serial),
        &signal_fields("NewStatus", "s"),
        &body,
    )?;
    write_message(
        stream,
        4,
        next_serial(serial),
        &signal_fields("NewIcon", ""),
        &[],
    )
}

fn reply_to_call(
    stream: &mut UnixStream,
    serial: &mut u32,
    message: &RawMessage,
    shared: &Arc<Mutex<StatusNotifierItem>>,
) -> std::io::Result<()> {
    let member = message.member.as_deref().unwrap_or("");
    let interface = message.interface.as_deref().unwrap_or("");
    if member == "Ping" {
        return method_return(stream, serial, message.serial, "", &[]);
    }
    if member == "Activate" || member == "ContextMenu" || member == "SecondaryActivate" {
        pending_actions()
            .lock()
            .expect("tray actions")
            .push(TrayAction::FocusHub);
        return method_return(stream, serial, message.serial, "", &[]);
    }
    if member == "Get" && (interface.is_empty() || interface.ends_with("Properties")) {
        let mut index = 0;
        let _iface = parse_string(&message.body, &mut index);
        let Some(property) = parse_string(&message.body, &mut index) else {
            return unknown_method(stream, serial, message.serial);
        };
        let (id, status) = notifier_snapshot(shared);
        let Some(value) = property_value(&id, &status, &property) else {
            return unknown_method(stream, serial, message.serial);
        };
        let mut body = Vec::new();
        push_property_variant(&mut body, &value);
        return method_return(stream, serial, message.serial, "v", &body);
    }
    if member == "GetAll" && (interface.is_empty() || interface.ends_with("Properties")) {
        let (id, status) = notifier_snapshot(shared);
        let mut body = Vec::new();
        push_str(&mut body, ITEM_INTERFACE);
        let (len_at, start) = begin_array(&mut body, 8);
        for (key, value) in item_properties(&id, &status) {
            align_to(&mut body, 8);
            push_str(&mut body, key);
            push_property_variant(&mut body, &value);
        }
        end_array(&mut body, len_at, start);
        let (len_at, start) = begin_array(&mut body, 4);
        end_array(&mut body, len_at, start);
        return method_return(stream, serial, message.serial, "sa{sv}as", &body);
    }
    unknown_method(stream, serial, message.serial)
}

enum PropValue {
    Str(String),
    Bool(bool),
    I32(i32),
}

fn notifier_snapshot(shared: &Arc<Mutex<StatusNotifierItem>>) -> (String, String) {
    let item = shared.lock().expect("notifier");
    (item.id.clone(), item.status.clone())
}

fn item_properties(id: &str, status: &str) -> Vec<(&'static str, PropValue)> {
    vec![
        ("Category", PropValue::Str("Communications".into())),
        ("Id", PropValue::Str(id.to_string())),
        ("Title", PropValue::Str(id.to_string())),
        ("Status", PropValue::Str(status.to_string())),
        ("IconName", PropValue::Str(icon_name(status).into())),
        ("ItemIsMenu", PropValue::Bool(false)),
        ("WindowId", PropValue::I32(0)),
    ]
}

fn property_value(id: &str, status: &str, name: &str) -> Option<PropValue> {
    item_properties(id, status)
        .into_iter()
        .find_map(|(key, value)| (key == name).then_some(value))
}

fn icon_name(status: &str) -> &'static str {
    if status == "NeedsAttention" || status == "Active" {
        "call-start"
    } else {
        "user-available"
    }
}

fn push_property_variant(buf: &mut Vec<u8>, value: &PropValue) {
    match value {
        PropValue::Str(text) => {
            push_sig(buf, "s");
            push_str(buf, text);
        }
        PropValue::Bool(flag) => {
            push_sig(buf, "b");
            push_u32(buf, u32::from(*flag));
        }
        PropValue::I32(number) => {
            push_sig(buf, "i");
            push_i32(buf, *number);
        }
    }
}

fn method_return(
    stream: &mut UnixStream,
    serial: &mut u32,
    reply_to: u32,
    signature: &str,
    body: &[u8],
) -> std::io::Result<()> {
    let mut fields = Vec::new();
    push_field(&mut fields, 5, "u", |buf| push_u32(buf, reply_to));
    if !signature.is_empty() {
        push_field(&mut fields, 8, "g", |buf| push_sig(buf, signature));
    }
    write_message(stream, 2, next_serial(serial), &fields, body)
}

fn unknown_method(stream: &mut UnixStream, serial: &mut u32, reply_to: u32) -> std::io::Result<()> {
    let mut fields = Vec::new();
    push_field(&mut fields, 4, "s", |buf| {
        push_str(buf, "org.freedesktop.DBus.Error.UnknownMethod");
    });
    push_field(&mut fields, 5, "u", |buf| push_u32(buf, reply_to));
    write_message(stream, 3, next_serial(serial), &fields, &[])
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

fn signal_fields(member: &str, signature: &str) -> Vec<u8> {
    fields_for(None, ITEM_PATH, ITEM_INTERFACE, member, signature)
}

fn call_method(
    stream: &mut UnixStream,
    serial: &mut u32,
    fields: &[u8],
    body: &[u8],
) -> std::io::Result<RawMessage> {
    let sent = next_serial(serial);
    write_message(stream, 1, sent, fields, body)?;
    for _ in 0..32 {
        let message = read_message(stream)?;
        if message.reply_serial == Some(sent) {
            if message.kind == 3 {
                return Err(std::io::Error::other("dbus error"));
            }
            return Ok(message);
        }
    }
    Err(std::io::Error::other("dbus reply"))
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
    serial: u32,
    reply_serial: Option<u32>,
    interface: Option<String>,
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
        serial: u32::from_le_bytes(header[8..12].try_into().unwrap_or([0; 4])),
        reply_serial: parsed.reply_serial,
        interface: parsed.interface,
        member: parsed.member,
        body,
    })
}

struct ParsedFields {
    interface: Option<String>,
    member: Option<String>,
    reply_serial: Option<u32>,
}

fn parse_fields(buf: &[u8]) -> ParsedFields {
    let mut parsed = ParsedFields {
        interface: None,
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
                    2 => parsed.interface = Some(value),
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

fn push_u32(buf: &mut Vec<u8>, value: u32) {
    align_to(buf, 4);
    buf.extend_from_slice(&value.to_le_bytes());
}

fn push_i32(buf: &mut Vec<u8>, value: i32) {
    align_to(buf, 4);
    buf.extend_from_slice(&value.to_le_bytes());
}

fn push_str(buf: &mut Vec<u8>, value: &str) {
    let len = u32::try_from(value.len()).unwrap_or(0);
    push_u32(buf, len);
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
    use xbabel_core::{AccountId, ContextKind, SipTransport};
    use xbabel_store::{HubConfig, InMemorySecretStore, SqliteHubStore};

    fn sip_hub() -> (HubController, String, AccountId) {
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
    fn linux_hub_start_installs_a_status_notifier_driven_by_hub_tray_state() {
        let notifier = super::RecordingStatusNotifier::default();
        let (mut hub, _endpoint_id, account_id) = sip_hub();
        install_at_linux_hub_start(&mut hub, notifier.session());
        assert!(hub.tray_service_missing().is_none());
        assert_eq!(notifier.item_id(), "xbabel");
        assert_eq!(notifier.status(), "Passive");

        hub.receive_incoming_call(&account_id, 10);
        hub.sync_tray();
        assert_eq!(notifier.status(), "NeedsAttention");
    }

    #[test]
    fn hub_without_a_session_bus_reports_the_tray_missing_sentence_and_still_places_a_call() {
        use xbabel_core::{CallState, RecordingTray, TrayState};

        let (mut hub, endpoint_id, _account_id) = sip_hub();
        install_at_linux_hub_start(&mut hub, super::StatusNotifierSession::missing());
        assert_eq!(
            hub.tray_service_missing(),
            Some("Kein Tray-Dienst gebunden")
        );
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );

        let tray = RecordingTray::default();
        hub.attach_tray(Box::new(tray.clone()));
        hub.sync_tray();
        assert_eq!(tray.state(), TrayState::InCall);
    }

    #[test]
    fn headless_hub_reports_the_missing_bus_tray_sentence_without_opening_a_session_bus() {
        let _bus = SessionBusAddressGuard::clear();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        super::install_from_session_environment(&mut hub);
        assert_eq!(
            hub.tray_service_missing(),
            Some("Kein Tray-Dienst gebunden")
        );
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
}
