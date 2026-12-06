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
use crate::linux_dbus::{
    DbusMessage, align_to, begin_array, body_u32, end_array, fields_for, next_serial, parse_i32,
    parse_string, push_field, push_i32, push_sig, push_str, push_u32, read_message, unix_bus_path,
    write_message,
};
use xbabel_core::{Tray, TrayAction, TraySnapshot};

const STATUS_NOTIFIER_ID: &str = "xbabel";
/// Overlay drawn on the xbabel glyph while a Call is dialing or connected.
const CALL_EMBLEM_ICON: &str = "phone";
const ITEM_PATH: &str = "/StatusNotifierItem";
const ITEM_INTERFACE: &str = "org.kde.StatusNotifierItem";
const WATCHER_NAME: &str = "org.kde.StatusNotifierWatcher";
const WATCHER_PATH: &str = "/StatusNotifierWatcher";

fn pending_rows() -> &'static Mutex<Vec<xbabel_core::TrayMenuRow>> {
    static PENDING: Mutex<Vec<xbabel_core::TrayMenuRow>> = Mutex::new(Vec::new());
    &PENDING
}

/// A StatusNotifier pointer. The shell maps it with the Hub window focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusNotifierClick {
    Left,
    Middle,
    Right,
}

fn pending_clicks() -> &'static Mutex<Vec<StatusNotifierClick>> {
    static PENDING: Mutex<Vec<StatusNotifierClick>> = Mutex::new(Vec::new());
    &PENDING
}

/// Tray menu rows waiting for the Hub poll. Empty when no StatusNotifier is connected.
pub fn take_status_notifier_rows() -> Vec<xbabel_core::TrayMenuRow> {
    std::mem::take(&mut pending_rows().lock().expect("tray rows"))
}

/// Tray pointer clicks waiting for the Hub poll. Empty when no StatusNotifier is connected.
pub fn take_status_notifier_clicks() -> Vec<StatusNotifierClick> {
    std::mem::take(&mut pending_clicks().lock().expect("tray clicks"))
}

#[cfg(test)]
#[derive(Clone, Default)]
pub struct RecordingStatusNotifier {
    inner: Arc<Mutex<StatusNotifierItem>>,
}

#[derive(Clone, Default)]
pub(crate) struct StatusNotifierItem {
    id: String,
    status: String,
    icon_name: String,
    overlay_icon_name: String,
    attention_icon_name: String,
    tooltip: String,
    label: String,
    menu: Vec<xbabel_core::TrayMenuRow>,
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

/// Tests that clear `DBUS_SESSION_BUS_ADDRESS` share this lock so one restore
/// cannot land inside another test's empty-address window.
#[cfg(test)]
pub(crate) fn lock_session_bus_address() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|poison| poison.into_inner())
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
    fn set_state(&mut self, snapshot: TraySnapshot) {
        let status = if snapshot.attention {
            "NeedsAttention"
        } else if snapshot.shown {
            "Active"
        } else {
            "Passive"
        };
        {
            let mut item = self.inner.lock().expect("notifier");
            item.status = status.to_string();
            item.icon_name = snapshot.glyph.to_string();
            item.overlay_icon_name = if snapshot.call_emblem {
                CALL_EMBLEM_ICON.to_string()
            } else {
                String::new()
            };
            item.attention_icon_name = snapshot.glyph.to_string();
            item.tooltip = snapshot.tooltip.to_string();
            item.label = snapshot.unread_text.unwrap_or_default();
            item.menu = snapshot.menu;
        }
        if let Some(poke) = &self.poke {
            let _ = poke.send(());
        }
    }

    fn note_action(&mut self, _action: TrayAction) {}
}

fn status_notifier_name() -> String {
    format!("org.kde.StatusNotifierItem.xbabel-{}", std::process::id())
}

fn connect_status_notifier(address: &str) -> Option<StatusNotifierTray> {
    connect_status_notifier_result(address).ok()
}

fn connect_status_notifier_result(address: &str) -> std::io::Result<StatusNotifierTray> {
    let path = unix_bus_path(address).ok_or_else(|| std::io::Error::other("bus path"))?;
    let mut stream = UnixStream::connect(&path)?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    authenticate(&mut stream)?;
    let mut serial = 1u32;
    hello(&mut stream, &mut serial)?;
    let name = status_notifier_name();
    request_name(&mut stream, &mut serial, &name)?;
    let inner = Arc::new(Mutex::new(StatusNotifierItem {
        id: STATUS_NOTIFIER_ID.to_string(),
        status: "Active".to_string(),
        icon_name: STATUS_NOTIFIER_ID.to_string(),
        attention_icon_name: STATUS_NOTIFIER_ID.to_string(),
        tooltip: STATUS_NOTIFIER_ID.to_string(),
        ..StatusNotifierItem::default()
    }));
    let (poke_tx, poke_rx) = mpsc::channel();
    let (ready_tx, ready_rx) = mpsc::channel();
    let shared = Arc::clone(&inner);
    std::thread::Builder::new()
        .name("xbabel-status-notifier".into())
        .spawn(move || {
            let registered = register_item(&mut stream, &mut serial, &name, &shared).is_ok();
            let _ = ready_tx.send(registered);
            if registered {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
                serve(stream, serial, poke_rx, shared);
            }
        })
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    if ready_rx.recv_timeout(Duration::from_secs(2)) != Ok(true) {
        return Err(std::io::Error::other("watcher rejected the item"));
    }
    Ok(StatusNotifierTray {
        inner,
        poke: Some(poke_tx),
    })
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
        return Err(std::io::Error::other(format!("dbus auth: {line}")));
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

fn register_item(
    stream: &mut UnixStream,
    serial: &mut u32,
    name: &str,
    shared: &Arc<Mutex<StatusNotifierItem>>,
) -> std::io::Result<()> {
    let fields = fields_for(
        Some(WATCHER_NAME),
        WATCHER_PATH,
        WATCHER_NAME,
        "RegisterStatusNotifierItem",
        "s",
    );
    let mut body = Vec::new();
    push_str(&mut body, name);
    call_while_serving(stream, serial, &fields, &body, Some(shared))?;
    let _ = write_message(
        stream,
        4,
        next_serial(serial),
        &signal_fields("NewStatus", "s"),
        &{
            let mut body = Vec::new();
            push_str(&mut body, "Active");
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
    for member in [
        "NewIcon",
        "NewOverlayIcon",
        "NewAttentionIcon",
        "NewToolTip",
    ] {
        write_message(
            stream,
            4,
            next_serial(serial),
            &signal_fields(member, ""),
            &[],
        )?;
    }
    Ok(())
}

fn reply_to_call(
    stream: &mut UnixStream,
    serial: &mut u32,
    message: &DbusMessage,
    shared: &Arc<Mutex<StatusNotifierItem>>,
) -> std::io::Result<()> {
    let member = message.member.as_deref().unwrap_or("");
    let interface = message.interface.as_deref().unwrap_or("");
    if member == "Ping" {
        return method_return(stream, serial, message, "", &[]);
    }
    if let Some(click) = status_notifier_click(member) {
        pending_clicks().lock().expect("tray clicks").push(click);
        return method_return(stream, serial, message, "", &[]);
    }
    if member == "GetLayout" {
        let item = notifier_snapshot(shared);
        return method_return(
            stream,
            serial,
            message,
            "u(ia{sv}av)",
            &menu_layout_body(&item.menu),
        );
    }
    if member == "Event" {
        let mut index = 0;
        let id = parse_i32(&message.body, &mut index).unwrap_or(0);
        let event = parse_string(&message.body, &mut index).unwrap_or_default();
        let item = notifier_snapshot(shared);
        if event == "clicked"
            && let Some(row) = menu_row_at(&item.menu, id)
        {
            pending_rows().lock().expect("tray rows").push(row);
        }
        return method_return(stream, serial, message, "", &[]);
    }
    if member == "Get" && (interface.is_empty() || interface.ends_with("Properties")) {
        let mut index = 0;
        let _iface = parse_string(&message.body, &mut index);
        let Some(property) = parse_string(&message.body, &mut index) else {
            return unknown_method(stream, serial, message);
        };
        let item = notifier_snapshot(shared);
        let Some(value) = property_value(&item, &property) else {
            return unknown_method(stream, serial, message);
        };
        let mut body = Vec::new();
        push_property_variant(&mut body, &value);
        return method_return(stream, serial, message, "v", &body);
    }
    if member == "GetAll" && (interface.is_empty() || interface.ends_with("Properties")) {
        let item = notifier_snapshot(shared);
        let mut body = Vec::new();
        let (len_at, start) = begin_array(&mut body, 8);
        for (key, value) in item_properties(&item) {
            align_to(&mut body, 8);
            push_str(&mut body, key);
            push_property_variant(&mut body, &value);
        }
        end_array(&mut body, len_at, start);
        return method_return(stream, serial, message, "a{sv}", &body);
    }
    unknown_method(stream, serial, message)
}

fn status_notifier_click(member: &str) -> Option<StatusNotifierClick> {
    match member {
        "Activate" => Some(StatusNotifierClick::Left),
        "SecondaryActivate" => Some(StatusNotifierClick::Middle),
        "ContextMenu" => Some(StatusNotifierClick::Right),
        _ => None,
    }
}

const MENU_PATH: &str = "/StatusNotifierItem/Menu";

fn menu_row_at(menu: &[xbabel_core::TrayMenuRow], id: i32) -> Option<xbabel_core::TrayMenuRow> {
    if (1..1_000).contains(&id) {
        let index = usize::try_from(id.checked_sub(1)?).ok()?;
        return menu.get(index).cloned();
    }
    if id >= 1_000 {
        let offset = id - 1_000;
        let parent = usize::try_from(offset / 10).ok()?;
        let child = usize::try_from(offset % 10).ok()?;
        let xbabel_core::TrayMenuRow::Presence { choices, .. } = menu.get(parent)? else {
            return None;
        };
        let choice = choices.get(child)?;
        return Some(xbabel_core::TrayMenuRow::PresenceChoice {
            status: choice.status,
        });
    }
    None
}

fn menu_layout_body(menu: &[xbabel_core::TrayMenuRow]) -> Vec<u8> {
    let mut body = Vec::new();
    push_u32(&mut body, 1);
    align_to(&mut body, 8);
    push_i32(&mut body, 0);
    push_string_dict(&mut body, &[("children-display", "submenu")]);
    let (len_at, start) = begin_array(&mut body, 8);
    for (index, row) in menu.iter().enumerate() {
        let id = i32::try_from(index + 1).unwrap_or(i32::MAX);
        let (label, kind) = menu_row_label(row);
        align_to(&mut body, 8);
        push_sig(&mut body, "(ia{sv}av)");
        align_to(&mut body, 8);
        push_i32(&mut body, id);
        let choices = match row {
            xbabel_core::TrayMenuRow::Presence { choices, .. } => choices.as_slice(),
            _ => &[],
        };
        if choices.is_empty() {
            push_string_dict(&mut body, &[("label", label), ("type", kind)]);
        } else {
            push_string_dict(
                &mut body,
                &[
                    ("label", label),
                    ("type", kind),
                    ("children-display", "submenu"),
                ],
            );
        }
        let (child_len, child_start) = begin_array(&mut body, 8);
        for (child_index, choice) in choices.iter().enumerate() {
            let child_id = presence_choice_id(index, child_index);
            align_to(&mut body, 8);
            push_sig(&mut body, "(ia{sv}av)");
            align_to(&mut body, 8);
            push_i32(&mut body, child_id);
            push_presence_choice_dict(&mut body, &choice.label, choice.marked, choice.locked);
            let (nested_len, nested_start) = begin_array(&mut body, 8);
            end_array(&mut body, nested_len, nested_start);
        }
        end_array(&mut body, child_len, child_start);
    }
    end_array(&mut body, len_at, start);
    body
}

fn menu_row_label(row: &xbabel_core::TrayMenuRow) -> (&str, &'static str) {
    match row {
        xbabel_core::TrayMenuRow::Separator => ("", "separator"),
        xbabel_core::TrayMenuRow::Event { label, .. }
        | xbabel_core::TrayMenuRow::Answer { label }
        | xbabel_core::TrayMenuRow::Reject { label }
        | xbabel_core::TrayMenuRow::Mute { label }
        | xbabel_core::TrayMenuRow::Hangup { label }
        | xbabel_core::TrayMenuRow::Settings { label }
        | xbabel_core::TrayMenuRow::Quit { label } => (label, "standard"),
        xbabel_core::TrayMenuRow::Presence { title, .. } => (title, "standard"),
        xbabel_core::TrayMenuRow::PresenceChoice { .. } => ("", "standard"),
    }
}

fn presence_choice_id(parent_index: usize, child_index: usize) -> i32 {
    let parent = i32::try_from(parent_index).unwrap_or(0);
    let child = i32::try_from(child_index).unwrap_or(0);
    1_000 + parent * 10 + child
}

fn push_presence_choice_dict(buf: &mut Vec<u8>, label: &str, marked: bool, locked: bool) {
    let (len_at, start) = begin_array(buf, 8);
    for (key, value) in [
        ("label", label),
        ("type", "standard"),
        ("toggle-type", "radio"),
    ] {
        align_to(buf, 8);
        push_str(buf, key);
        push_sig(buf, "s");
        push_str(buf, value);
    }
    align_to(buf, 8);
    push_str(buf, "toggle-state");
    push_sig(buf, "i");
    push_i32(buf, i32::from(marked));
    align_to(buf, 8);
    push_str(buf, "enabled");
    push_sig(buf, "b");
    push_u32(buf, u32::from(!locked));
    end_array(buf, len_at, start);
}

fn push_string_dict(buf: &mut Vec<u8>, entries: &[(&str, &str)]) {
    let (len_at, start) = begin_array(buf, 8);
    for (key, value) in entries {
        align_to(buf, 8);
        push_str(buf, key);
        push_sig(buf, "s");
        push_str(buf, value);
    }
    end_array(buf, len_at, start);
}

enum PropValue {
    Str(String),
    Path(&'static str),
    Bool(bool),
    I32(i32),
    ToolTip {
        icon: String,
        title: String,
    },
    Pixmap {
        width: i32,
        height: i32,
        pixels: Vec<u8>,
    },
}

fn notifier_snapshot(shared: &Arc<Mutex<StatusNotifierItem>>) -> StatusNotifierItem {
    shared.lock().expect("notifier").clone()
}

fn item_properties(item: &StatusNotifierItem) -> Vec<(&'static str, PropValue)> {
    vec![
        ("Category", PropValue::Str("Communications".into())),
        ("Id", PropValue::Str(item.id.clone())),
        ("Title", PropValue::Str(item.id.clone())),
        ("Status", PropValue::Str(item.status.clone())),
        ("IconName", PropValue::Str(String::new())),
        ("IconPixmap", xbabel_glyph_pixmap()),
        ("AttentionIconPixmap", xbabel_glyph_pixmap()),
        (
            "OverlayIconName",
            PropValue::Str(item.overlay_icon_name.clone()),
        ),
        ("AttentionIconName", PropValue::Str(String::new())),
        (
            "ToolTip",
            PropValue::ToolTip {
                icon: item.icon_name.clone(),
                title: item.tooltip.clone(),
            },
        ),
        ("XAyatanaLabel", PropValue::Str(item.label.clone())),
        ("ItemIsMenu", PropValue::Bool(false)),
        ("Menu", PropValue::Path(MENU_PATH)),
        ("WindowId", PropValue::I32(0)),
    ]
}

fn property_value(item: &StatusNotifierItem, name: &str) -> Option<PropValue> {
    item_properties(item)
        .into_iter()
        .find_map(|(key, value)| (key == name).then_some(value))
}

fn push_property_variant(buf: &mut Vec<u8>, value: &PropValue) {
    match value {
        PropValue::Str(text) => {
            push_sig(buf, "s");
            push_str(buf, text);
        }
        PropValue::Path(path) => {
            push_sig(buf, "o");
            push_str(buf, path);
        }
        PropValue::Bool(flag) => {
            push_sig(buf, "b");
            push_u32(buf, u32::from(*flag));
        }
        PropValue::I32(number) => {
            push_sig(buf, "i");
            push_i32(buf, *number);
        }
        PropValue::ToolTip { icon, title } => {
            push_sig(buf, "(sa(iiay)ss)");
            align_to(buf, 8);
            push_str(buf, icon);
            let (len_at, start) = begin_array(buf, 8);
            end_array(buf, len_at, start);
            push_str(buf, title);
            push_str(buf, "");
        }
        PropValue::Pixmap {
            width,
            height,
            pixels,
        } => {
            push_sig(buf, "a(iiay)");
            push_pixmap_array(buf, *width, *height, pixels);
        }
    }
}

fn push_pixmap_array(buf: &mut Vec<u8>, width: i32, height: i32, pixels: &[u8]) {
    let (len_at, start) = begin_array(buf, 8);
    align_to(buf, 8);
    push_i32(buf, width);
    push_i32(buf, height);
    let (bytes_at, bytes_start) = begin_array(buf, 1);
    buf.extend_from_slice(pixels);
    end_array(buf, bytes_at, bytes_start);
    end_array(buf, len_at, start);
}

fn xbabel_glyph_pixmap() -> PropValue {
    static PIXMAP: std::sync::OnceLock<(i32, i32, Vec<u8>)> = std::sync::OnceLock::new();
    let (width, height, pixels) = PIXMAP.get_or_init(draw_tray_glyph);
    PropValue::Pixmap {
        width: *width,
        height: *height,
        pixels: pixels.clone(),
    }
}

/// Thick gold equalizer. The 32px app tile is mostly navy, which disappears on
/// a dark panel and leaves only a few gold pixels.
fn draw_tray_glyph() -> (i32, i32, Vec<u8>) {
    const SIZE: u32 = 32;
    let mut image = image::RgbaImage::new(SIZE, SIZE);
    let heights = [0.58_f32, 0.46, 0.72, 0.88, 1.0, 0.88, 0.72, 0.46];
    let bar_w = 3u32;
    let gap = 1u32;
    let max_h = SIZE - 2;
    let gold = image::Rgba([255, 204, 48, 255]);
    for (index, ratio) in heights.iter().enumerate() {
        let height = ((*ratio) * max_h as f32).round() as u32;
        let x = index as u32 * (bar_w + gap);
        let y = (SIZE - height) / 2;
        for py in y..y + height {
            for px in x..x + bar_w {
                image.put_pixel(px, py, gold);
            }
        }
    }
    let mut argb = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for pixel in image.pixels() {
        argb.extend_from_slice(&[pixel[3], pixel[0], pixel[1], pixel[2]]);
    }
    (SIZE as i32, SIZE as i32, argb)
}

fn method_return(
    stream: &mut UnixStream,
    serial: &mut u32,
    message: &DbusMessage,
    signature: &str,
    body: &[u8],
) -> std::io::Result<()> {
    let mut fields = Vec::new();
    push_field(&mut fields, 5, "u", |buf| push_u32(buf, message.serial));
    if let Some(sender) = &message.sender {
        push_field(&mut fields, 6, "s", |buf| push_str(buf, sender));
    }
    if !signature.is_empty() {
        push_field(&mut fields, 8, "g", |buf| push_sig(buf, signature));
    }
    write_message(stream, 2, next_serial(serial), &fields, body)
}

fn unknown_method(
    stream: &mut UnixStream,
    serial: &mut u32,
    message: &DbusMessage,
) -> std::io::Result<()> {
    let mut fields = Vec::new();
    push_field(&mut fields, 4, "s", |buf| {
        push_str(buf, "org.freedesktop.DBus.Error.UnknownMethod");
    });
    push_field(&mut fields, 5, "u", |buf| push_u32(buf, message.serial));
    if let Some(sender) = &message.sender {
        push_field(&mut fields, 6, "s", |buf| push_str(buf, sender));
    }
    write_message(stream, 3, next_serial(serial), &fields, &[])
}

fn signal_fields(member: &str, signature: &str) -> Vec<u8> {
    fields_for(None, ITEM_PATH, ITEM_INTERFACE, member, signature)
}

fn call_method(
    stream: &mut UnixStream,
    serial: &mut u32,
    fields: &[u8],
    body: &[u8],
) -> std::io::Result<DbusMessage> {
    call_while_serving(stream, serial, fields, body, None)
}

fn call_while_serving(
    stream: &mut UnixStream,
    serial: &mut u32,
    fields: &[u8],
    body: &[u8],
    shared: Option<&Arc<Mutex<StatusNotifierItem>>>,
) -> std::io::Result<DbusMessage> {
    let sent = next_serial(serial);
    write_message(stream, 1, sent, fields, body)?;
    for _ in 0..32 {
        let message = read_message(stream)?;
        if message.reply_serial == Some(sent) {
            if message.kind == 3 {
                let detail = String::from_utf8_lossy(&message.body);
                return Err(std::io::Error::other(format!("dbus error: {detail}")));
            }
            return Ok(message);
        }
        if message.kind == 1 {
            match shared {
                Some(shared) => reply_to_call(stream, serial, &message, shared)?,
                None => unknown_method(stream, serial, &message)?,
            }
        }
    }
    Err(std::io::Error::other("dbus reply"))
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
        assert_eq!(notifier.status(), "Active");

        hub.receive_incoming_call(&account_id, 10);
        hub.sync_tray();
        assert_eq!(notifier.status(), "NeedsAttention");
    }

    #[test]
    fn register_answers_a_property_call_before_the_watcher_replies() {
        use std::os::unix::net::UnixStream;
        use std::sync::{Arc, Mutex};

        let (mut ours, mut theirs) = UnixStream::pair().expect("pair");
        ours.set_read_timeout(Some(std::time::Duration::from_millis(400)))
            .expect("timeout");
        theirs
            .set_read_timeout(Some(std::time::Duration::from_millis(400)))
            .expect("timeout");
        let shared = Arc::new(Mutex::new(super::StatusNotifierItem {
            id: "xbabel".into(),
            status: "Active".into(),
            icon_name: "xbabel".into(),
            ..super::StatusNotifierItem::default()
        }));
        let watcher = std::thread::spawn(move || {
            let incoming = super::read_message(&mut theirs).expect("register");
            let mut fields = super::fields_for(
                None,
                super::ITEM_PATH,
                "org.freedesktop.DBus.Properties",
                "GetAll",
                "s",
            );
            super::push_field(&mut fields, 7, "s", |buf| super::push_str(buf, ":1.42"));
            let mut body = Vec::new();
            super::push_str(&mut body, super::ITEM_INTERFACE);
            super::write_message(&mut theirs, 1, 7, &fields, &body).expect("get all");
            let answer = super::read_message(&mut theirs).expect("item answered");
            assert_eq!(answer.kind, 2);
            assert_eq!(answer.destination.as_deref(), Some(":1.42"));
            assert_eq!(answer.signature.as_deref(), Some("a{sv}"));
            let mut fields = Vec::new();
            super::push_field(&mut fields, 5, "u", |buf| {
                super::push_u32(buf, incoming.serial);
            });
            super::write_message(&mut theirs, 2, 8, &fields, &[]).expect("return");
        });
        let mut serial = 1;
        let fields = super::fields_for(
            Some(super::WATCHER_NAME),
            super::WATCHER_PATH,
            super::WATCHER_NAME,
            "RegisterStatusNotifierItem",
            "s",
        );
        let mut body = Vec::new();
        super::push_str(&mut body, "org.kde.StatusNotifierItem.xbabel.1");
        super::call_while_serving(&mut ours, &mut serial, &fields, &body, Some(&shared))
            .expect("register finished");
        watcher.join().expect("watcher");
    }

    #[test]
    fn status_notifier_sends_the_xbabel_glyph_as_a_pixmap() {
        let props = super::item_properties(&super::StatusNotifierItem::default());
        let pixmap = props
            .iter()
            .find(|(name, _)| *name == "IconPixmap")
            .expect("pixmap");
        let super::PropValue::Pixmap {
            width,
            height,
            pixels,
        } = &pixmap.1
        else {
            panic!("icon pixmap");
        };
        assert!(*width > 0 && *height > 0);
        assert_eq!(
            pixels.len(),
            usize::try_from(*width * *height * 4).unwrap_or(0)
        );
        let gold = pixels
            .chunks(4)
            .filter(|pixel| pixel[0] > 200 && pixel[1] > 180 && pixel[2] > 140 && pixel[3] < 90)
            .count();
        let area = usize::try_from(*width * *height).unwrap_or(1);
        assert!(
            gold * 100 / area >= 35,
            "gold covers {gold} of {area}"
        );
        let icon_name = props
            .iter()
            .find(|(name, _)| *name == "IconName")
            .expect("icon name");
        assert!(matches!(icon_name.1, super::PropValue::Str(ref text) if text.is_empty()));
    }

    #[test]
    fn status_notifier_name_is_a_valid_well_known_name() {
        let name = super::status_notifier_name();
        assert!(name.len() <= 255);
        for element in name.split('.') {
            let first = element.chars().next().expect("element");
            assert!(first.is_ascii_alphabetic() || first == '_', "{element}");
        }
    }

    #[test]
    fn session_watcher_lists_the_xbabel_item_when_one_is_running() {
        let Ok(address) = std::env::var("DBUS_SESSION_BUS_ADDRESS") else {
            return;
        };
        let watcher = std::process::Command::new("busctl")
            .args(["--user", "status", "org.kde.StatusNotifierWatcher"])
            .output();
        if !watcher.is_ok_and(|output| output.status.success()) {
            return;
        }
        let tray = super::connect_status_notifier_result(&address).expect("item");
        let listed = std::process::Command::new("busctl")
            .args([
                "--user",
                "get-property",
                "org.kde.StatusNotifierWatcher",
                "/StatusNotifierWatcher",
                "org.kde.StatusNotifierWatcher",
                "RegisteredStatusNotifierItems",
            ])
            .output()
            .expect("list");
        let text = String::from_utf8_lossy(&listed.stdout);
        assert!(text.contains("xbabel"), "watcher list: {text}");
        let status = std::process::Command::new("timeout")
            .args([
                "3",
                "busctl",
                "--user",
                "get-property",
                &super::status_notifier_name(),
                "/StatusNotifierItem",
                "org.kde.StatusNotifierItem",
                "Status",
            ])
            .output()
            .expect("status");
        let status_text = String::from_utf8_lossy(&status.stdout);
        assert!(
            status.status.success() && status_text.contains("Active"),
            "status: {status_text} {}",
            String::from_utf8_lossy(&status.stderr)
        );
        drop(tray);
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
        let _session_bus = super::lock_session_bus_address();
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

    #[test]
    fn status_notifier_menu_offers_answer_reject_mute_and_hangup_and_a_click_raises_the_hub() {
        use std::os::unix::net::UnixStream;
        use std::sync::{Arc, Mutex};
        use std::time::Duration;
        use xbabel_core::TrayMenuRow;

        let _ = super::take_status_notifier_rows();
        let (mut client, server) = UnixStream::pair().expect("socket pair");
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("client timeout");
        server
            .set_read_timeout(Some(Duration::from_millis(200)))
            .expect("server timeout");
        let menu = vec![
            TrayMenuRow::Answer {
                label: "Answer".into(),
            },
            TrayMenuRow::Reject {
                label: "Reject".into(),
            },
            TrayMenuRow::Mute {
                label: "Mute".into(),
            },
            TrayMenuRow::Hangup {
                label: "Hangup".into(),
            },
        ];
        let shared = Arc::new(Mutex::new(super::StatusNotifierItem {
            id: "xbabel".into(),
            status: "Active".into(),
            menu: menu.clone(),
            ..super::StatusNotifierItem::default()
        }));
        let (_poke_tx, poke_rx) = std::sync::mpsc::channel();
        let item = Arc::clone(&shared);
        std::thread::spawn(move || super::serve(server, 1, poke_rx, item));

        let mut serial = 1u32;
        let layout = menu_call(
            &mut client,
            &mut serial,
            "/StatusNotifierItem/Menu",
            "com.canonical.dbusmenu",
            "GetLayout",
            "uias",
            &layout_request(),
        );
        let labels = String::from_utf8_lossy(&layout);
        for label in ["Answer", "Reject", "Mute", "Hangup"] {
            assert!(labels.contains(label), "{labels}");
        }
        for (id, row) in menu.into_iter().enumerate() {
            let _ = menu_call(
                &mut client,
                &mut serial,
                "/StatusNotifierItem/Menu",
                "com.canonical.dbusmenu",
                "Event",
                "isvu",
                &click_body(i32::try_from(id + 1).expect("id")),
            );
            assert_eq!(super::take_status_notifier_rows(), vec![row]);
        }
        let _ = menu_call(
            &mut client,
            &mut serial,
            super::ITEM_PATH,
            super::ITEM_INTERFACE,
            "Activate",
            "is",
            &activate_body(),
        );
        assert_eq!(
            super::take_status_notifier_clicks(),
            vec![super::StatusNotifierClick::Left]
        );
        assert!(super::take_status_notifier_rows().is_empty());
        let _ = menu_call(
            &mut client,
            &mut serial,
            super::ITEM_PATH,
            super::ITEM_INTERFACE,
            "SecondaryActivate",
            "is",
            &activate_body(),
        );
        assert_eq!(
            super::take_status_notifier_clicks(),
            vec![super::StatusNotifierClick::Middle]
        );
        let _ = menu_call(
            &mut client,
            &mut serial,
            super::ITEM_PATH,
            super::ITEM_INTERFACE,
            "ContextMenu",
            "is",
            &activate_body(),
        );
        assert_eq!(
            super::take_status_notifier_clicks(),
            vec![super::StatusNotifierClick::Right]
        );
        assert!(super::take_status_notifier_rows().is_empty());
    }

    fn menu_call(
        stream: &mut std::os::unix::net::UnixStream,
        serial: &mut u32,
        path: &str,
        interface: &str,
        member: &str,
        signature: &str,
        body: &[u8],
    ) -> Vec<u8> {
        let fields = super::fields_for(None, path, interface, member, signature);
        super::call_method(stream, serial, &fields, body)
            .expect(member)
            .body
    }

    fn layout_request() -> Vec<u8> {
        let mut body = Vec::new();
        super::push_u32(&mut body, 0);
        super::push_i32(&mut body, -1);
        let (len_at, start) = super::begin_array(&mut body, 4);
        super::end_array(&mut body, len_at, start);
        body
    }

    fn click_body(id: i32) -> Vec<u8> {
        let mut body = Vec::new();
        super::push_i32(&mut body, id);
        super::push_str(&mut body, "clicked");
        super::push_sig(&mut body, "s");
        super::push_str(&mut body, "");
        super::push_u32(&mut body, 0);
        body
    }

    fn activate_body() -> Vec<u8> {
        let mut body = Vec::new();
        super::push_i32(&mut body, 0);
        super::push_u32(&mut body, 0);
        body
    }
}
