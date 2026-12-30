//! Linux-first process and URL boundaries (ADR-0002).
//! Windows and macOS adapters can implement the same traits later.

use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::{PresenceStatus, ProviderError};

/// A process argv handed to a `ProcessSpawner`. Callers do not spawn it themselves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessCommand {
    pub program: String,
    pub args: Vec<String>,
    /// Chromium's DevTools pipe: the spawner hands it fd 3 and fd 4 and registers the
    /// connection under this id (`--remote-debugging-pipe`).
    pub devtools: Option<crate::cdp_pipe::DevtoolsId>,
}

/// A spawned process the caller can stop. The concrete OS child stays behind this trait.
pub trait ManagedProcess: Send {
    fn try_exited(&mut self) -> bool;
    fn stop(&mut self);
}

/// Starts browser and helper processes. The Linux adapter is `OsProcessSpawner`.
pub trait ProcessSpawner: Send {
    fn chromium_binary(&self) -> Option<String>;
    fn spawn(&self, command: &ProcessCommand) -> Result<Box<dyn ManagedProcess>, ProviderError>;
}

/// Opens an http(s) URL in the desktop environment. The Linux adapter is `XdgUrlOpener`.
pub trait UrlOpener: Send + Sync {
    fn open_url(&self, url: &str) -> Result<(), ProviderError>;
}

/// What the tray paints for one Hub moment.
///
/// The icon stays shown on one xbabel glyph. Idle is not a status the desktop may hide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraySnapshot {
    pub shown: bool,
    pub glyph: &'static str,
    /// True only while a Call is ringing.
    pub attention: bool,
    /// True while a Call is dialing or connected.
    pub call_emblem: bool,
    /// Absent at zero. The count of Conversations and Channels with unread, not a sum of those counts.
    pub unread_text: Option<String>,
    /// Always `xbabel`, in either InterfaceLanguage.
    pub tooltip: &'static str,
    /// Menu rows in order. The event row is present only when that UnifiedEvent owns the Today slot.
    pub menu: Vec<TrayMenuRow>,
}

/// One Presence choice inside the tray submenu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayPresenceChoice {
    pub status: PresenceStatus,
    pub label: String,
    /// True when every publishing Account reports this Presence, or when InCall is shown.
    pub marked: bool,
    /// True while a Call is ringing, dialing, or connected.
    pub locked: bool,
}

/// One tray menu row the Hub reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayMenuRow {
    /// The UnifiedEvent that owns the Today slot. `label` is the event title.
    Event { id: String, label: String },
    /// Answer, with the Hub's existing label.
    Answer { label: String },
    /// Reject, with the Hub's existing label.
    Reject { label: String },
    /// Mute, with the Hub's existing label.
    Mute { label: String },
    /// Hangup, with the Hub's existing label.
    Hangup { label: String },
    /// Sits immediately above Settings when a row precedes it.
    Separator,
    /// Settings, with the Hub's existing section label.
    Settings { label: String },
    /// Quit. Always last. Beenden or Quit.
    Quit { label: String },
    /// Presence submenu. Present only when a connected Account can accept a choice.
    Presence {
        title: String,
        choices: Vec<TrayPresenceChoice>,
    },
    /// A Presence choice the user picked from the submenu.
    PresenceChoice { status: PresenceStatus },
}

/// What choosing a tray row asks the shell to do. The test process does not exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayShellRequest {
    /// Show and raise the Hub window.
    Show,
    /// End the process. The shell does this. The test does not exit.
    EndProcess,
}

impl Default for TraySnapshot {
    fn default() -> Self {
        Self {
            shown: true,
            glyph: "xbabel",
            attention: false,
            call_emblem: false,
            unread_text: None,
            tooltip: "xbabel",
            menu: Vec::new(),
        }
    }
}

/// Visual state for the system tray (telephony-focus).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TrayState {
    #[default]
    Idle,
    Ringing,
    InCall,
}

/// Actions the tray (or global hotkeys) can request from the Hub.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Answer,
    Reject,
    Mute,
    Hangup,
}

/// A pointer event the shell turns into show, hide, the menu, or nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayPointer {
    /// Left click. `focused` is whether the Hub window is the focused window.
    Left { focused: bool },
    /// The window close control.
    Close,
    /// Middle click. It does not show, hide, or open the menu.
    Middle,
    /// Right click. The shell opens the menu and leaves the window as it is.
    Right,
}

/// What the shell does with the Hub window for one pointer event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayPointerDecision {
    Show,
    Hide,
    /// Middle click: the shell leaves the window as it is.
    None,
    /// Right click: the menu, not a show or a hide.
    Menu,
}

/// Maps a tray pointer to show, hide, the menu, or nothing.
/// The shell calls this. It does not change the Hub section.
pub fn tray_pointer_decision(pointer: TrayPointer) -> TrayPointerDecision {
    match pointer {
        TrayPointer::Left { focused: true } | TrayPointer::Close => TrayPointerDecision::Hide,
        TrayPointer::Left { focused: false } => TrayPointerDecision::Show,
        TrayPointer::Middle => TrayPointerDecision::None,
        TrayPointer::Right => TrayPointerDecision::Menu,
    }
}

/// Platform tray surface. Production uses StatusNotifier; tests use `RecordingTray`.
pub trait Tray {
    fn set_state(&mut self, snapshot: TraySnapshot);
    fn note_action(&mut self, action: TrayAction);
}

/// Records tray updates without touching StatusNotifier.
#[derive(Debug, Clone, Default)]
pub struct RecordingTray {
    inner: Arc<Mutex<RecordingTrayLog>>,
}

#[derive(Debug, Default)]
struct RecordingTrayLog {
    snapshot: TraySnapshot,
    actions: Vec<TrayAction>,
}

impl RecordingTray {
    pub fn state(&self) -> TrayState {
        let snapshot = self.inner.lock().expect("tray").snapshot.clone();
        if snapshot.attention {
            TrayState::Ringing
        } else if snapshot.call_emblem {
            TrayState::InCall
        } else {
            TrayState::Idle
        }
    }

    pub fn actions(&self) -> Vec<TrayAction> {
        self.inner.lock().expect("tray").actions.clone()
    }
}

impl Tray for RecordingTray {
    fn set_state(&mut self, snapshot: TraySnapshot) {
        self.inner.lock().expect("tray").snapshot = snapshot;
    }

    fn note_action(&mut self, action: TrayAction) {
        self.inner.lock().expect("tray").actions.push(action);
    }
}

/// Identifiers for global call hotkeys (never `Ctrl+K`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HotkeyId {
    Mute,
    Answer,
    Hangup,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HotkeyBinding {
    pub id: HotkeyId,
    pub chord: String,
}

/// Registers and observes global hotkeys. Tests use `RecordingHotkeys`.
pub trait Hotkeys {
    fn bind(&mut self, binding: HotkeyBinding) -> Result<(), ProviderError>;
    fn note_fired(&mut self, id: HotkeyId);
}

#[derive(Debug, Clone, Default)]
pub struct RecordingHotkeys {
    inner: Arc<Mutex<RecordingHotkeysLog>>,
}

#[derive(Debug, Default)]
struct RecordingHotkeysLog {
    bindings: Vec<HotkeyBinding>,
    fired: Vec<HotkeyId>,
}

impl RecordingHotkeys {
    pub fn bindings(&self) -> Vec<HotkeyBinding> {
        self.inner.lock().expect("hotkeys").bindings.clone()
    }

    pub fn fired(&self) -> Vec<HotkeyId> {
        self.inner.lock().expect("hotkeys").fired.clone()
    }
}

impl Hotkeys for RecordingHotkeys {
    fn bind(&mut self, binding: HotkeyBinding) -> Result<(), ProviderError> {
        if binding.chord.eq_ignore_ascii_case("Ctrl+K") {
            return Err(ProviderError::new(
                "Ctrl+K ist für die Command Palette reserviert",
            ));
        }
        self.inner.lock().expect("hotkeys").bindings.push(binding);
        Ok(())
    }

    fn note_fired(&mut self, id: HotkeyId) {
        self.inner.lock().expect("hotkeys").fired.push(id);
    }
}

struct OsChild {
    child: Child,
    devtools: Option<crate::cdp_pipe::DevtoolsId>,
}

impl ManagedProcess for OsChild {
    fn try_exited(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(Some(_)) | Err(_))
    }

    fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(devtools) = self.devtools.take() {
            crate::cdp_pipe::unregister(devtools);
        }
    }
}

/// Spawns processes with `std::process::Command`.
#[derive(Debug, Default)]
pub struct OsProcessSpawner;

impl ProcessSpawner for OsProcessSpawner {
    fn chromium_binary(&self) -> Option<String> {
        crate::cdp::detect_chromium_binary().map(str::to_string)
    }

    fn spawn(&self, command: &ProcessCommand) -> Result<Box<dyn ManagedProcess>, ProviderError> {
        let on_host;
        let command = if crate::flatpak::is_sandboxed() {
            on_host = crate::flatpak::browser_on_host(command);
            &on_host
        } else {
            command
        };
        let mut os_command = Command::new(&command.program);
        os_command
            .args(&command.args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let failed = |err: std::io::Error| {
            ProviderError::new(format!(
                "Prozess '{}' starten fehlgeschlagen: {err}",
                command.program
            ))
        };
        let child = match command.devtools {
            Some(devtools) => {
                let (child, pipe) =
                    crate::cdp_pipe::spawn_on_pipe(&mut os_command).map_err(failed)?;
                crate::cdp_pipe::register(devtools, pipe);
                child
            }
            None => os_command.spawn().map_err(failed)?,
        };
        Ok(Box::new(OsChild {
            child,
            devtools: command.devtools,
        }))
    }
}

/// Opens a URL with `xdg-open`.
#[derive(Debug, Default)]
pub struct XdgUrlOpener;

/// Why `XdgUrlOpener` refused a link: fixed, it never repeats the link.
pub const NOT_A_WEB_LINK: &str = "only http and https links open";

/// `true` for an `http` or `https` URL, the only links the **Hub** hands to the desktop.
pub fn is_web_link(url: &str) -> bool {
    let Some((scheme, rest)) = url.split_once("://") else {
        return false;
    };
    !rest.is_empty()
        && (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
}

impl UrlOpener for XdgUrlOpener {
    fn open_url(&self, url: &str) -> Result<(), ProviderError> {
        // `file://`, `smb://` or a custom handler would start another program (audit B6).
        if !is_web_link(url) {
            return Err(ProviderError::new(NOT_A_WEB_LINK));
        }
        Command::new("xdg-open")
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|err| ProviderError::new(format!("URL öffnen fehlgeschlagen: {err}")))
    }
}

struct RecordingChild {
    exited: Arc<AtomicBool>,
}

impl ManagedProcess for RecordingChild {
    fn try_exited(&mut self) -> bool {
        self.exited.load(Ordering::Relaxed)
    }

    fn stop(&mut self) {}
}

/// Records spawn requests and does not start an OS process.
#[derive(Debug, Clone, Default)]
pub struct RecordingProcessSpawner {
    commands: Arc<Mutex<Vec<ProcessCommand>>>,
    binary: Arc<Mutex<Option<String>>>,
    exited: Arc<Mutex<Vec<Arc<AtomicBool>>>>,
    exit_on_spawn: bool,
}

impl RecordingProcessSpawner {
    pub fn with_binary(binary: impl Into<String>) -> Self {
        Self {
            commands: Arc::new(Mutex::new(Vec::new())),
            binary: Arc::new(Mutex::new(Some(binary.into()))),
            exited: Arc::new(Mutex::new(Vec::new())),
            exit_on_spawn: false,
        }
    }

    /// The spawned process is already gone, as when Chromium exits before a page exists.
    pub fn already_exited(mut self) -> Self {
        self.exit_on_spawn = true;
        self
    }

    /// Marks the most recently spawned process as exited.
    pub fn mark_latest_exited(&self) {
        let exited = self.exited.lock().expect("exit flags");
        if let Some(flag) = exited.last() {
            flag.store(true, Ordering::Relaxed);
        }
    }

    pub fn commands(&self) -> Vec<ProcessCommand> {
        self.commands.lock().expect("spawn log").clone()
    }
}

impl ProcessSpawner for RecordingProcessSpawner {
    fn chromium_binary(&self) -> Option<String> {
        self.binary
            .lock()
            .expect("binary")
            .clone()
            .or_else(|| Some("chromium-test".into()))
    }

    fn spawn(&self, command: &ProcessCommand) -> Result<Box<dyn ManagedProcess>, ProviderError> {
        self.commands
            .lock()
            .expect("spawn log")
            .push(command.clone());
        let exited = Arc::new(AtomicBool::new(self.exit_on_spawn));
        self.exited
            .lock()
            .expect("exit flags")
            .push(Arc::clone(&exited));
        Ok(Box::new(RecordingChild { exited }))
    }
}

/// Records URLs and does not call `xdg-open`.
#[derive(Debug, Default)]
pub struct RecordingUrlOpener {
    pub urls: Mutex<Vec<String>>,
}

impl RecordingUrlOpener {
    pub fn urls(&self) -> Vec<String> {
        self.urls.lock().expect("url log").clone()
    }
}

impl UrlOpener for RecordingUrlOpener {
    fn open_url(&self, url: &str) -> Result<(), ProviderError> {
        self.urls.lock().expect("url log").push(url.to_string());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focused_left_click_hides_the_hub_window() {
        assert_eq!(
            tray_pointer_decision(TrayPointer::Left { focused: true }),
            TrayPointerDecision::Hide
        );
    }

    #[test]
    fn unfocused_left_click_shows_the_hub_window() {
        assert_eq!(
            tray_pointer_decision(TrayPointer::Left { focused: false }),
            TrayPointerDecision::Show
        );
    }

    #[test]
    fn close_control_hides_the_hub_window() {
        assert_eq!(
            tray_pointer_decision(TrayPointer::Close),
            TrayPointerDecision::Hide
        );
    }

    #[test]
    fn middle_click_does_nothing() {
        assert_eq!(
            tray_pointer_decision(TrayPointer::Middle),
            TrayPointerDecision::None
        );
    }

    #[test]
    fn right_click_is_the_menu_and_does_not_show_or_hide() {
        assert_eq!(
            tray_pointer_decision(TrayPointer::Right),
            TrayPointerDecision::Menu
        );
    }

    #[test]
    fn the_desktop_opener_refuses_a_file_link() {
        let refused = XdgUrlOpener
            .open_url("file:///etc/passwd")
            .expect_err("refused");
        assert_eq!(refused.to_string(), NOT_A_WEB_LINK);
    }

    #[test]
    fn the_desktop_opener_refuses_a_share_or_custom_scheme_link() {
        for url in ["smb://host/share", "evil-handler:payload", "not a url"] {
            let refused = XdgUrlOpener.open_url(url).expect_err("refused");
            assert_eq!(refused.to_string(), NOT_A_WEB_LINK, "{url}");
        }
    }

    #[test]
    fn only_http_and_https_count_as_web_links_in_any_case() {
        assert!(is_web_link("https://example.org/news"));
        assert!(is_web_link("HTTP://example.org"));
        assert!(!is_web_link("javascript:alert(1)"));
        assert!(!is_web_link("httpx://example.org"));
    }

    #[test]
    fn authorization_url_is_handed_to_the_opener() {
        let opener = RecordingUrlOpener::default();
        opener
            .open_url("https://accounts.google.com/o/oauth2/v2/auth?state=abc")
            .expect("open");
        assert_eq!(
            opener.urls(),
            vec!["https://accounts.google.com/o/oauth2/v2/auth?state=abc".to_string()]
        );
    }

    #[test]
    fn spawner_records_chromium_argv_without_starting_a_process() {
        let spawner = RecordingProcessSpawner::with_binary("chromium-test");
        let command = ProcessCommand {
            program: spawner.chromium_binary().expect("binary"),
            args: vec![
                "--app=https://meet.jit.si/room".into(),
                "--user-data-dir=/tmp/xbabel/stage/work".into(),
                "--remote-debugging-pipe".into(),
                "--no-first-run".into(),
            ],
            devtools: Some(7),
        };
        spawner.spawn(&command).expect("spawn");
        let recorded = spawner.commands();
        assert_eq!(recorded.len(), 1);
        assert_eq!(recorded[0].program, "chromium-test");
        assert!(
            recorded[0]
                .args
                .iter()
                .any(|arg| arg == "--app=https://meet.jit.si/room")
        );
        assert!(
            recorded[0]
                .args
                .iter()
                .any(|arg| arg.starts_with("--user-data-dir="))
        );
    }
}
