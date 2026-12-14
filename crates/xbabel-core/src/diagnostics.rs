//! Secret-free **DiagnosticEvent** lines for the Hub process.

use std::cell::RefCell;
use std::fs::OpenOptions;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Mutex;

/// Severity of a **DiagnosticEvent**. `warn` is the floor when `RUST_LOG` is unset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

struct LevelFact {
    level: DiagnosticLevel,
    name: &'static str,
    rank: u8,
    log_level: log::Level,
}

const LEVELS: &[LevelFact] = &[
    LevelFact {
        level: DiagnosticLevel::Error,
        name: "error",
        rank: 5,
        log_level: log::Level::Error,
    },
    LevelFact {
        level: DiagnosticLevel::Warn,
        name: "warn",
        rank: 4,
        log_level: log::Level::Warn,
    },
    LevelFact {
        level: DiagnosticLevel::Info,
        name: "info",
        rank: 3,
        log_level: log::Level::Info,
    },
    LevelFact {
        level: DiagnosticLevel::Debug,
        name: "debug",
        rank: 2,
        log_level: log::Level::Debug,
    },
    LevelFact {
        level: DiagnosticLevel::Trace,
        name: "trace",
        rank: 1,
        log_level: log::Level::Trace,
    },
];

impl DiagnosticLevel {
    fn fact(self) -> &'static LevelFact {
        LEVELS
            .iter()
            .find(|fact| fact.level == self)
            .expect("diagnostic level")
    }

    fn as_str(self) -> &'static str {
        self.fact().name
    }

    fn rank(self) -> u8 {
        self.fact().rank
    }

    fn keeps(self, event: Self) -> bool {
        event.rank() >= self.rank()
    }
}

/// An error we own. [`record_failure`] copies `message` and `code` and does not read a foreign source.
#[derive(Debug)]
pub struct DiagnosticFailure {
    pub message: String,
    pub code: String,
    pub http_url: Option<String>,
    pub browser_text: Option<String>,
    pub library_message: Option<String>,
}

/// Whether a break is input the user can correct, or an unexpected failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BreakClass {
    /// Empty passphrase, duplicate name, and other input failures. Recorded at `info`.
    ExpectedInput,
    /// Provider abort, sync break, or a file that should exist and does not. Recorded at `warn`.
    Unexpected,
}

/// One secret-free developer record. Callers pass our message and our code.
pub struct DiagnosticEvent {
    pub level: DiagnosticLevel,
    pub subsystem: &'static str,
    pub message: String,
    pub provider: Option<String>,
    pub account: Option<String>,
    pub code: Option<String>,
    pub host: Option<String>,
}

/// Lines recorded on this thread after [`install_capture`].
pub struct Capture {
    lines: Rc<RefCell<Vec<String>>>,
}

struct Filter {
    global: DiagnosticLevel,
    overrides: Vec<(String, DiagnosticLevel)>,
    /// `RUST_LOG=off` drops every level, including `error`. A panic bypasses this.
    drop_all: bool,
}

impl Filter {
    fn floor_for(&self, subsystem: &str) -> DiagnosticLevel {
        self.overrides
            .iter()
            .rev()
            .find(|(target, _)| target == subsystem)
            .map(|(_, level)| *level)
            .unwrap_or(self.global)
    }

    fn keeps_event(&self, subsystem: &str, level: DiagnosticLevel) -> bool {
        !self.drop_all && self.floor_for(subsystem).keeps(level)
    }
}

struct CaptureState {
    lines: Rc<RefCell<Vec<String>>>,
    filter: Filter,
}

struct InstalledFile {
    path: PathBuf,
    filter: Filter,
    mirror_stderr: bool,
    file_unavailable: bool,
}

thread_local! {
    static CAPTURE: RefCell<Option<CaptureState>> = const { RefCell::new(None) };
}

static INSTALLED_FILE: Mutex<Option<InstalledFile>> = Mutex::new(None);

/// Drop a file sink installed earlier in this process. Tests use this so a
/// resolve failure is observed on stderr, not in another test's log.
#[doc(hidden)]
pub fn clear_installed_for_test() {
    *INSTALLED_FILE.lock().expect("diagnostics file") = None;
}

/// Install `diagnostics.log` in `directory` for this process.
///
/// A missing directory is created. A later install in the same directory appends.
/// Kept lines go to the file and, when stderr is a terminal, to stderr as well.
/// If the file cannot be created, installation still completes: one notice goes to
/// stderr, and later kept lines of this run go there too.
pub fn install_in(directory: &Path) {
    install_in_with(directory, std::env::var("RUST_LOG").ok().as_deref());
}

/// Like [`install_in`], with `rust_log` as the filter (same grammar as `RUST_LOG`).
/// `None` keeps the default floor (`warn`). The process `RUST_LOG` is not read.
pub fn install_in_with(directory: &Path, rust_log: Option<&str>) {
    let path = directory.join("diagnostics.log");
    let create_error = match std::fs::create_dir_all(directory) {
        Ok(()) => open_log(&path).err(),
        Err(err) => Some(err),
    };
    if let Some(err) = &create_error {
        let _ = writeln!(std::io::stderr(), "could not create diagnostics.log: {err}");
    }
    *INSTALLED_FILE.lock().expect("diagnostics file") = Some(InstalledFile {
        path,
        filter: parse_filter(rust_log),
        mirror_stderr: std::io::stderr().is_terminal(),
        file_unavailable: create_error.is_some(),
    });
}

/// Install an in-memory capture for the current thread. Nothing is written to the data directory.
///
/// The capture keeps the default floor (`warn`) and never reads the process `RUST_LOG`,
/// so tests running in parallel cannot change each other's filter.
pub fn install_capture() -> Capture {
    install_capture_filtered(parse_filter(None))
}

/// Like [`install_capture`], with `rust_log` as the filter (same grammar as `RUST_LOG`).
pub fn install_capture_with(rust_log: &str) -> Capture {
    install_capture_filtered(parse_filter(Some(rust_log)))
}

fn install_capture_filtered(filter: Filter) -> Capture {
    let lines = Rc::new(RefCell::new(Vec::new()));
    CAPTURE.with(|slot| {
        *slot.borrow_mut() = Some(CaptureState {
            lines: Rc::clone(&lines),
            filter,
        });
    });
    Capture { lines }
}

impl Capture {
    /// Lines recorded since this capture was installed, oldest first.
    pub fn lines(&self) -> Vec<String> {
        self.lines.borrow().clone()
    }
}

/// Record an expected input failure at `info`, or an unexpected break at `warn`.
pub fn record_break(
    subsystem: &'static str,
    class: BreakClass,
    message: impl Into<String>,
    code: impl Into<String>,
) {
    let level = match class {
        BreakClass::ExpectedInput => DiagnosticLevel::Info,
        BreakClass::Unexpected => DiagnosticLevel::Warn,
    };
    record(DiagnosticEvent {
        level,
        subsystem,
        message: message.into(),
        code: Some(code.into()),
        provider: None,
        account: None,
        host: None,
    });
}

/// Record our message and our code. The foreign source on `failure` is not read.
pub fn record_failure(
    subsystem: &'static str,
    level: DiagnosticLevel,
    failure: &DiagnosticFailure,
) {
    record(DiagnosticEvent {
        level,
        subsystem,
        message: failure.message.clone(),
        code: Some(failure.code.clone()),
        provider: None,
        account: None,
        host: None,
    });
}

/// Record one **DiagnosticEvent** into the capture installed on this thread.
/// With no capture, a kept line is appended to the installed file.
pub fn record(event: DiagnosticEvent) {
    deliver(&event, true);
}

/// Install the process panic hook. The hook writes one **DiagnosticEvent** even when
/// the active filter would drop `error`, then continues so the panic still propagates.
pub fn install_panic_hook() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            record_panic(info);
            previous(info);
        }));
    });
}

/// Message text as it may go into the log (audit B9): a URL keeps its scheme, host and
/// port, never its path or query; an e-mail address becomes `<email>`. Graph `$filter`s
/// and the people named in them stay off the disk.
pub fn redact_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let next_url = ["https://", "http://"]
            .iter()
            .filter_map(|scheme| rest.find(scheme))
            .min();
        let Some(start) = next_url else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        let end = tail
            .find(|ch: char| ch.is_whitespace() || matches!(ch, '"' | '\'' | '<' | '>' | ')'))
            .unwrap_or(tail.len());
        let url = &tail[..end];
        let scheme_end = url.find("://").map(|at| at + 3).unwrap_or(0);
        match url[scheme_end..].find(['/', '?', '#']) {
            Some(cut) => {
                out.push_str(&url[..scheme_end + cut]);
                out.push_str("/…");
            }
            None => out.push_str(url),
        }
        rest = &tail[end..];
    }
    mask_emails(&out)
}

/// Replaces each `user@example.com` word part with `<email>`.
fn mask_emails(text: &str) -> String {
    let is_mail_char = |ch: char| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-' | '+');
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '@' {
            let mut left = out.len();
            while left > 0 {
                let previous = out[..left].chars().next_back().expect("char");
                if !is_mail_char(previous) {
                    break;
                }
                left -= previous.len_utf8();
            }
            let mut right = index + 1;
            while right < chars.len() && is_mail_char(chars[right]) {
                right += 1;
            }
            let domain: String = chars[index + 1..right].iter().collect();
            let domain = domain.trim_end_matches('.');
            if left < out.len() && domain.contains('.') {
                out.truncate(left);
                out.push_str("<email>");
                index += 1 + domain.chars().count();
                continue;
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

/// The crates whose `log` records reach the log: the **Hub**'s own, the Teams Engine's and
/// the WebRTC stack of its **Call**s.
/// HTTP, TLS and SDK crates log URLs and headers, so they stay out (audit B9).
pub fn log_target_kept(target: &str) -> bool {
    let name = crate_name(target);
    name.starts_with("xbabel") || matches!(name, "session" | "chatsvc" | "calling" | "libwebrtc")
}

/// Attach the Teams library's `log` facade to this **DiagnosticEvent** stream and filter.
pub fn install_teams_log() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let _ = log::set_logger(&TEAMS_LOG);
    });
    log::set_max_level(log::LevelFilter::Trace);
}

struct TeamsLog;

static TEAMS_LOG: TeamsLog = TeamsLog;

impl log::Log for TeamsLog {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        log_target_kept(metadata.target())
    }

    fn log(&self, logged: &log::Record<'_>) {
        if !log_target_kept(logged.target()) {
            return;
        }
        let level = diagnostic_level(logged.level());
        record(DiagnosticEvent {
            level,
            subsystem: static_target(crate_name(logged.target())),
            message: logged.args().to_string(),
            provider: None,
            account: None,
            host: None,
            code: None,
        });
    }

    fn flush(&self) {}
}

/// The subsystem is the crate name: the target text before `::`.
fn crate_name(target: &str) -> &str {
    match target.split("::").next() {
        Some(name) if !name.is_empty() => name,
        _ => target,
    }
}

/// Log targets are not `'static` in the `log` crate's type. Crate names are few and live for the process.
fn static_target(target: &str) -> &'static str {
    use std::sync::OnceLock;
    static TARGETS: OnceLock<Mutex<Vec<&'static str>>> = OnceLock::new();
    let mut targets = TARGETS
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("log targets");
    if let Some(known) = targets.iter().copied().find(|known| *known == target) {
        return known;
    }
    let leaked: &'static str = Box::leak(target.to_string().into_boxed_str());
    targets.push(leaked);
    leaked
}

fn record_panic(info: &std::panic::PanicHookInfo<'_>) {
    let (message, code) = if let Some(text) = info.payload_as_str() {
        (text.to_string(), None)
    } else {
        (String::new(), Some("panic".to_string()))
    };
    deliver(
        &DiagnosticEvent {
            level: DiagnosticLevel::Error,
            subsystem: "panic",
            message,
            provider: None,
            account: None,
            host: None,
            code,
        },
        false,
    );
}

fn deliver(event: &DiagnosticEvent, honor_filter: bool) {
    let captured = CAPTURE.with(|slot| {
        let state = slot.borrow();
        let Some(state) = state.as_ref() else {
            return false;
        };
        if !honor_filter || state.filter.keeps_event(event.subsystem, event.level) {
            state.lines.borrow_mut().push(format_line(event));
        }
        true
    });
    if !captured {
        write_installed(event, honor_filter);
    }
}

const MAX_LOG_BYTES: u64 = 1024 * 1024;
const MAX_LOG_FILES: u8 = 5;

fn restrict_to_owner(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
}

fn open_log(path: &Path) -> std::io::Result<std::fs::File> {
    let file = OpenOptions::new().create(true).append(true).open(path)?;
    restrict_to_owner(path);
    Ok(file)
}

fn write_installed(event: &DiagnosticEvent, honor_filter: bool) {
    let installed = INSTALLED_FILE.lock().expect("diagnostics file");
    let Some(installed) = installed.as_ref() else {
        if !honor_filter || filter_from_env().keeps_event(event.subsystem, event.level) {
            let _ = writeln!(std::io::stderr(), "{}", format_line(event));
        }
        return;
    };
    if honor_filter && !installed.filter.keeps_event(event.subsystem, event.level) {
        return;
    }
    let mirror_stderr = installed.mirror_stderr;
    let file_unavailable = installed.file_unavailable;
    let line = format_line(event);
    if file_unavailable {
        let _ = writeln!(std::io::stderr(), "{line}");
        return;
    }
    let mut file = match open_log(&installed.path) {
        Ok(file) => file,
        Err(_) => return,
    };
    let len = file.metadata().map(|meta| meta.len()).unwrap_or(0);
    let incoming = (line.len() + 1) as u64;
    if len > 0 && len.saturating_add(incoming) > MAX_LOG_BYTES {
        drop(file);
        file = match rotate_log(&installed.path) {
            Ok(file) => file,
            Err(_) => match open_log(&installed.path) {
                Ok(file) => file,
                Err(_) => return,
            },
        };
    }
    let _ = writeln!(file, "{line}");
    if mirror_stderr {
        let _ = writeln!(std::io::stderr(), "{line}");
    }
}

fn rotate_log(path: &Path) -> std::io::Result<std::fs::File> {
    let oldest_index = MAX_LOG_FILES - 1;
    let oldest = rotated_path(path, oldest_index);
    if oldest.exists() {
        std::fs::remove_file(&oldest)?;
    }
    for index in (1..oldest_index).rev() {
        let from = rotated_path(path, index);
        if from.exists() {
            std::fs::rename(from, rotated_path(path, index + 1))?;
        }
    }
    std::fs::rename(path, rotated_path(path, 1))?;
    open_log(path)
}

fn rotated_path(path: &Path, index: u8) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{index}"));
    path.with_file_name(name)
}

fn filter_from_env() -> Filter {
    parse_filter(std::env::var("RUST_LOG").ok().as_deref())
}

/// Unset or empty `RUST_LOG` is `warn`. A bare level is the floor for every subsystem.
/// `target=level` changes that subsystem and leaves the others at the floor.
fn parse_filter(raw: Option<&str>) -> Filter {
    let mut global = DiagnosticLevel::Warn;
    let mut overrides = Vec::new();
    let mut drop_all = false;
    let raw = raw.unwrap_or("");
    for part in raw.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some((target, level)) = part.split_once('=') {
            if let Some(level) = parse_level(level.trim()) {
                let target = target.trim();
                if !target.is_empty() {
                    overrides.push((target.to_string(), level));
                }
            }
        } else if part == "off" {
            drop_all = true;
        } else if let Some(level) = parse_level(part) {
            global = level;
            drop_all = false;
        }
    }
    Filter {
        global,
        overrides,
        drop_all,
    }
}

fn diagnostic_level(level: log::Level) -> DiagnosticLevel {
    LEVELS
        .iter()
        .find(|fact| fact.log_level == level)
        .expect("log level")
        .level
}

fn parse_level(raw: &str) -> Option<DiagnosticLevel> {
    LEVELS
        .iter()
        .find(|fact| fact.name == raw)
        .map(|fact| fact.level)
}

fn fold_text(value: &str) -> String {
    value.replace("\r\n", " ").replace(['\n', '\r'], " ")
}

fn format_line(event: &DiagnosticEvent) -> String {
    let stamp = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ");
    let mut line = format!(
        "{stamp} {} {} \"{}\"",
        event.level.as_str(),
        fold_text(event.subsystem),
        fold_text(&redact_text(&event.message))
    );
    if let Some(provider) = &event.provider {
        push_field(&mut line, "provider", provider);
    }
    if let Some(account) = &event.account {
        push_field(&mut line, "account", account);
    }
    if let Some(code) = &event.code {
        push_field(&mut line, "code", code);
    }
    if let Some(host) = event.host.as_deref().and_then(host_and_port) {
        push_field(&mut line, "host", &host);
    }
    line
}

fn push_field(line: &mut String, name: &str, value: &str) {
    let value = fold_text(value);
    line.push(' ');
    line.push_str(name);
    line.push('=');
    line.push_str(&value);
}

/// Host and optional port. Userinfo, path, and query stay off the line.
fn host_and_port(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parsed = if trimmed.contains("://") {
        url::Url::parse(trimmed).ok()?
    } else {
        url::Url::parse(&format!("http://{trimmed}")).ok()?
    };
    let host = parsed.host_str()?;
    match parsed.port() {
        Some(port) => Some(format!("{host}:{port}")),
        None => Some(host.to_string()),
    }
}

/// PTY and pipe capture for tests. Not a product seam.
#[doc(hidden)]
pub mod test_stderr {
    use std::ffi::CStr;
    use std::fs::OpenOptions;
    use std::io::Read;
    use std::os::fd::AsRawFd;
    use std::os::unix::net::UnixStream;

    unsafe extern "C" {
        fn grantpt(fd: i32) -> i32;
        fn unlockpt(fd: i32) -> i32;
        fn ptsname_r(fd: i32, buf: *mut i8, buflen: usize) -> i32;
        #[link_name = "dup"]
        fn c_dup(fd: i32) -> i32;
        #[link_name = "dup2"]
        fn c_dup2(oldfd: i32, newfd: i32) -> i32;
        #[link_name = "close"]
        fn c_close(fd: i32) -> i32;
        #[link_name = "fcntl"]
        fn c_fcntl(fd: i32, cmd: i32, ...) -> i32;
    }

    pub struct CapturedStderr {
        saved: i32,
        reader: Box<dyn Read>,
    }

    impl CapturedStderr {
        pub fn terminal() -> Self {
            let master = OpenOptions::new()
                .read(true)
                .write(true)
                .open("/dev/ptmx")
                .expect("ptmx");
            // SAFETY: `master` is an open PTY master. The caller serializes stderr
            // swaps, and `ptsname_r` writes into `name_buf`.
            unsafe {
                assert_eq!(grantpt(master.as_raw_fd()), 0, "grantpt");
                assert_eq!(unlockpt(master.as_raw_fd()), 0, "unlockpt");
                let mut name_buf = [0i8; 64];
                assert_eq!(
                    ptsname_r(master.as_raw_fd(), name_buf.as_mut_ptr(), name_buf.len()),
                    0,
                    "ptsname_r"
                );
                let name = CStr::from_ptr(name_buf.as_ptr())
                    .to_str()
                    .expect("pts name")
                    .to_string();
                let slave = OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(name)
                    .expect("pts");
                set_nonblock(master.as_raw_fd());
                Self::swap_stderr(slave.as_raw_fd(), Box::new(master))
            }
        }

        pub fn detached() -> Self {
            let (reader, writer) = UnixStream::pair().expect("socketpair");
            reader.set_nonblocking(true).expect("nonblock");
            // SAFETY: `writer` is one end of a private socketpair, not a terminal.
            unsafe { Self::swap_stderr(writer.as_raw_fd(), Box::new(reader)) }
        }

        /// Replace stderr with `fd` until this value is dropped.
        unsafe fn swap_stderr(fd: i32, reader: Box<dyn Read>) -> Self {
            // SAFETY: the caller serializes stderr swaps and passes a live fd.
            let saved = unsafe { c_dup(2) };
            assert!(saved >= 0, "dup stderr");
            assert_eq!(unsafe { c_dup2(fd, 2) }, 2, "dup2 stderr");
            Self { saved, reader }
        }

        pub fn contents(&mut self) -> String {
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                match self.reader.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(err) => panic!("read stderr: {err}"),
                }
            }
            String::from_utf8_lossy(&buf).into_owned()
        }
    }

    impl Drop for CapturedStderr {
        fn drop(&mut self) {
            // SAFETY: `saved` is the stderr fd saved by `swap_stderr` on this thread.
            unsafe {
                c_dup2(self.saved, 2);
                c_close(self.saved);
            }
        }
    }

    fn set_nonblock(fd: i32) {
        // SAFETY: `fd` is the PTY master opened for this capture. Linux F_GETFL=3, F_SETFL=4, O_NONBLOCK=0o4000.
        unsafe {
            let flags = c_fcntl(fd, 3);
            assert!(flags >= 0, "F_GETFL");
            assert!(c_fcntl(fd, 4, flags | 0o4000) >= 0, "F_SETFL");
        }
    }
}

#[cfg(test)]
mod tests;
