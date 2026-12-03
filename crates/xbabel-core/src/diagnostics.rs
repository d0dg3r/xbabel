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
        filter: filter_from_env(),
        mirror_stderr: std::io::stderr().is_terminal(),
        file_unavailable: create_error.is_some(),
    });
}

/// Install an in-memory capture for the current thread. Nothing is written to the data directory.
pub fn install_capture() -> Capture {
    let lines = Rc::new(RefCell::new(Vec::new()));
    CAPTURE.with(|slot| {
        *slot.borrow_mut() = Some(CaptureState {
            lines: Rc::clone(&lines),
            filter: filter_from_env(),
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
    fn enabled(&self, _metadata: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, logged: &log::Record<'_>) {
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

/// Unset or empty `RUST_LOG` is `warn`. A bare level is the floor for every subsystem.
/// `target=level` changes that subsystem and leaves the others at the floor.
fn filter_from_env() -> Filter {
    let mut global = DiagnosticLevel::Warn;
    let mut overrides = Vec::new();
    let mut drop_all = false;
    let Ok(raw) = std::env::var("RUST_LOG") else {
        return Filter {
            global,
            overrides,
            drop_all,
        };
    };
    if raw.trim().is_empty() {
        return Filter {
            global,
            overrides,
            drop_all,
        };
    }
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
        fold_text(&event.message)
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
mod tests {
    use super::test_stderr::CapturedStderr;
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::Mutex;

    static RUST_LOG_LOCK: Mutex<()> = Mutex::new(());
    static FILE_INSTALL_LOCK: Mutex<()> = Mutex::new(());

    fn lock_file_install() -> std::sync::MutexGuard<'static, ()> {
        FILE_INSTALL_LOCK.lock().expect("file install lock")
    }

    struct RustLogGuard {
        previous: Option<String>,
        _lock: std::sync::MutexGuard<'static, ()>,
    }

    impl RustLogGuard {
        fn set(value: Option<&str>) -> Self {
            let _lock = RUST_LOG_LOCK.lock().expect("RUST_LOG lock");
            let previous = std::env::var("RUST_LOG").ok();
            apply_rust_log(value);
            Self { previous, _lock }
        }
    }

    impl Drop for RustLogGuard {
        fn drop(&mut self) {
            apply_rust_log(self.previous.as_deref());
        }
    }

    fn apply_rust_log(value: Option<&str>) {
        // SAFETY: every writer of `RUST_LOG` in this module holds `RUST_LOG_LOCK`.
        match value {
            Some(value) => unsafe { std::env::set_var("RUST_LOG", value) },
            None => unsafe { std::env::remove_var("RUST_LOG") },
        }
    }

    #[test]
    fn recorded_line_carries_utc_time_level_subsystem_message_and_code() {
        let capture = install_capture();
        let before = chrono::Utc::now();
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: "provider sync broke".to_string(),
            code: Some("sync_break".to_string()),
            provider: None,
            account: None,
            host: None,
        });
        let after = chrono::Utc::now();
        let lines = capture.lines();
        assert_eq!(lines.len(), 1, "{lines:?}");
        let line = &lines[0];
        let (stamp, rest) = line.split_once(' ').expect("timestamp");
        assert_eq!(stamp.len(), 24, "{stamp}");
        assert!(stamp.as_bytes().get(19) == Some(&b'.'), "{stamp}");
        assert!(stamp.ends_with('Z'), "{stamp}");
        let instant = chrono::DateTime::parse_from_rfc3339(stamp)
            .expect("utc timestamp")
            .with_timezone(&chrono::Utc);
        assert!(
            instant.timestamp_millis() >= before.timestamp_millis()
                && instant.timestamp_millis() <= after.timestamp_millis(),
            "{instant} not in {before}..={after}"
        );
        assert_eq!(
            rest,
            "warn xbabel_core \"provider sync broke\" code=sync_break"
        );
    }

    #[test]
    fn newline_in_the_message_stays_on_the_same_line() {
        let capture = install_capture();
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: "sync\nbroke\r\nagain".to_string(),
            code: Some("sync_break".to_string()),
            provider: None,
            account: None,
            host: None,
        });
        let lines = capture.lines();
        assert_eq!(lines.len(), 1, "{lines:?}");
        let line = &lines[0];
        assert!(!line.contains('\n'), "{line:?}");
        assert!(!line.contains('\r'), "{line:?}");
        let rest = line.split_once(' ').expect("timestamp").1;
        assert_eq!(
            rest,
            "warn xbabel_core \"sync broke again\" code=sync_break"
        );
    }

    #[test]
    fn a_break_in_any_printed_field_stays_on_one_line() {
        let capture = install_capture();
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel\ncore",
            message: "sync broke".to_string(),
            provider: Some("tea\nms".to_string()),
            account: Some("ac\rc".to_string()),
            code: Some("co\r\nde".to_string()),
            host: Some("https://calendar.example/a\nb".to_string()),
        });
        let lines = capture.lines();
        assert_eq!(lines.len(), 1, "{lines:?}");
        let line = &lines[0];
        assert!(!line.contains('\n'), "{line:?}");
        assert!(!line.contains('\r'), "{line:?}");
        let rest = line.split_once(' ').expect("timestamp").1;
        assert_eq!(
            rest,
            "warn xbabel core \"sync broke\" provider=tea ms account=ac c code=co de host=calendar.example"
        );
    }

    #[test]
    fn allowed_fields_keep_host_and_port_only() {
        let capture = install_capture();
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: "provider sync broke".to_string(),
            provider: Some("teams".to_string()),
            account: Some("acc-1".to_string()),
            code: Some("sync_break".to_string()),
            host: Some(
                "https://user:s3cret@calendar.example:8443/cal/path?token=abc&cookie=xyz"
                    .to_string(),
            ),
        });
        let lines = capture.lines();
        assert_eq!(lines.len(), 1, "{lines:?}");
        let rest = lines[0].split_once(' ').expect("timestamp").1;
        assert_eq!(
            rest,
            "warn xbabel_core \"provider sync broke\" provider=teams account=acc-1 code=sync_break host=calendar.example:8443"
        );
    }

    #[test]
    fn foreign_source_is_omitted_and_our_message_and_code_remain() {
        let capture = install_capture();
        record_failure(
            "xbabel_core",
            DiagnosticLevel::Warn,
            &DiagnosticFailure {
                message: "provider sync broke".to_string(),
                code: "sync_break".to_string(),
                http_url: Some(
                    "https://user:s3cret@evil.example/inbox?access_token=abc".to_string(),
                ),
                browser_text: Some("browser-cookie=supersecret-browser".to_string()),
                library_message: Some("library-says Bearer eyJ.library".to_string()),
            },
        );
        let lines = capture.lines();
        assert_eq!(lines.len(), 1, "{lines:?}");
        let line = &lines[0];
        assert!(!line.contains("s3cret"), "{line}");
        assert!(!line.contains("evil.example"), "{line}");
        assert!(!line.contains("access_token"), "{line}");
        assert!(!line.contains("supersecret-browser"), "{line}");
        assert!(!line.contains("eyJ.library"), "{line}");
        let rest = line.split_once(' ').expect("timestamp").1;
        assert_eq!(
            rest,
            "warn xbabel_core \"provider sync broke\" code=sync_break"
        );
    }

    #[test]
    fn debug_line_has_no_body_mail_calendar_token_cookie_or_keyring_field() {
        let _log = RustLogGuard::set(Some("debug"));
        let capture = install_capture();
        record(DiagnosticEvent {
            level: DiagnosticLevel::Debug,
            subsystem: "xbabel_core",
            message: "provider sync broke".to_string(),
            provider: Some("teams".to_string()),
            account: Some("acc-1".to_string()),
            code: Some("sync_break".to_string()),
            host: Some("graph.microsoft.com".to_string()),
        });
        let lines = capture.lines();
        assert_eq!(lines.len(), 1, "{lines:?}");
        let rest = lines[0].split_once(' ').expect("timestamp").1;
        assert_eq!(
            rest,
            "debug xbabel_core \"provider sync broke\" provider=teams account=acc-1 code=sync_break host=graph.microsoft.com"
        );
        for field in [
            "body=",
            "mail=",
            "calendar=",
            "token=",
            "cookie=",
            "keyring=",
        ] {
            assert!(!lines[0].contains(field), "{field} in {}", lines[0]);
        }
    }

    #[test]
    fn one_event_does_not_emit_an_enter_or_exit_line() {
        let capture = install_capture();
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: "provider sync broke".to_string(),
            code: Some("sync_break".to_string()),
            provider: None,
            account: None,
            host: None,
        });
        let lines = capture.lines();
        assert_eq!(lines.len(), 1, "{lines:?}");
        let lower = lines[0].to_ascii_lowercase();
        assert!(!lower.contains("enter"), "{lower}");
        assert!(!lower.contains("exit"), "{lower}");
    }

    #[test]
    fn unset_rust_log_keeps_warn_and_drops_info_and_debug() {
        let _log = RustLogGuard::set(None);
        let capture = install_capture();
        record(DiagnosticEvent {
            level: DiagnosticLevel::Info,
            subsystem: "xbabel_core",
            message: "empty passphrase note".to_string(),
            code: Some("empty_passphrase".to_string()),
            provider: None,
            account: None,
            host: None,
        });
        record(DiagnosticEvent {
            level: DiagnosticLevel::Debug,
            subsystem: "xbabel_core",
            message: "socket detail".to_string(),
            code: None,
            provider: None,
            account: None,
            host: None,
        });
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: "provider sync broke".to_string(),
            code: Some("sync_break".to_string()),
            provider: None,
            account: None,
            host: None,
        });
        let lines = capture.lines();
        assert!(
            lines
                .iter()
                .all(|line| !line.contains("empty passphrase note")),
            "{lines:?}"
        );
        assert!(
            lines.iter().all(|line| !line.contains("socket detail")),
            "{lines:?}"
        );
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].contains(" warn "), "{lines:?}");
        assert!(lines[0].contains("\"provider sync broke\""), "{lines:?}");
    }

    #[test]
    fn rust_log_target_shows_debug_only_for_that_subsystem() {
        let _log = RustLogGuard::set(Some("xbabel_teams=debug"));
        let capture = install_capture();
        record(DiagnosticEvent {
            level: DiagnosticLevel::Debug,
            subsystem: "xbabel_teams",
            message: "teams socket detail".to_string(),
            code: None,
            provider: None,
            account: None,
            host: None,
        });
        record(DiagnosticEvent {
            level: DiagnosticLevel::Debug,
            subsystem: "xbabel_core",
            message: "core socket detail".to_string(),
            code: None,
            provider: None,
            account: None,
            host: None,
        });
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: "core still warns".to_string(),
            code: None,
            provider: None,
            account: None,
            host: None,
        });
        let lines = capture.lines();
        assert!(
            lines.iter().any(|line| {
                line.contains(" debug ")
                    && line.contains("xbabel_teams")
                    && line.contains("\"teams socket detail\"")
            }),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .all(|line| !line.contains("core socket detail")),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .any(|line| line.contains(" warn ") && line.contains("\"core still warns\"")),
            "{lines:?}"
        );
    }

    #[test]
    fn global_rust_log_error_hides_warn() {
        let _log = RustLogGuard::set(Some("error"));
        let capture = install_capture();
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: "provider sync broke".to_string(),
            code: Some("sync_break".to_string()),
            provider: None,
            account: None,
            host: None,
        });
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_teams",
            message: "teams sync broke".to_string(),
            code: Some("sync_break".to_string()),
            provider: None,
            account: None,
            host: None,
        });
        record(DiagnosticEvent {
            level: DiagnosticLevel::Error,
            subsystem: "xbabel_core",
            message: "provider aborted".to_string(),
            code: Some("provider_abort".to_string()),
            provider: None,
            account: None,
            host: None,
        });
        let lines = capture.lines();
        assert!(
            lines
                .iter()
                .all(|line| !line.contains("provider sync broke")
                    && !line.contains("teams sync broke")),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .any(|line| { line.contains(" error ") && line.contains("\"provider aborted\"") }),
            "{lines:?}"
        );
    }

    #[test]
    fn expected_input_is_absent_at_the_default_level() {
        let _log = RustLogGuard::set(None);
        let capture = install_capture();
        record_break(
            "xbabel_core",
            BreakClass::ExpectedInput,
            "empty passphrase",
            "empty_passphrase",
        );
        record_break(
            "xbabel_core",
            BreakClass::Unexpected,
            "provider aborted",
            "provider_abort",
        );
        let lines = capture.lines();
        assert!(
            lines.iter().all(|line| !line.contains("empty passphrase")),
            "{lines:?}"
        );
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(
            lines[0].contains(" warn ") || lines[0].contains(" error "),
            "{lines:?}"
        );
        assert!(lines[0].contains("\"provider aborted\""), "{lines:?}");
        assert!(lines[0].contains("code=provider_abort"), "{lines:?}");
    }

    #[test]
    fn panic_is_recorded_when_the_filter_drops_error_and_still_propagates() {
        let _log = RustLogGuard::set(Some("off"));
        let capture = install_capture();
        install_panic_hook();
        record(DiagnosticEvent {
            level: DiagnosticLevel::Error,
            subsystem: "xbabel_core",
            message: "ordinary error stays out".to_string(),
            code: Some("provider_abort".to_string()),
            provider: None,
            account: None,
            host: None,
        });
        let panicked = std::panic::catch_unwind(|| panic!("hub task panicked"));
        assert!(panicked.is_err(), "panic was swallowed");
        let lines = capture.lines();
        assert!(
            lines
                .iter()
                .all(|line| !line.contains("ordinary error stays out")),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .any(|line| { line.contains(" panic ") && line.contains("\"hub task panicked\"") }),
            "{lines:?}"
        );
    }

    #[test]
    fn non_text_panic_payload_is_code_panic_without_those_bytes() {
        let capture = install_capture();
        install_panic_hook();
        let panicked = std::panic::catch_unwind(|| {
            std::panic::panic_any(b"opaque-panic-bytes-9f3a".to_vec());
        });
        assert!(panicked.is_err(), "panic was swallowed");
        let lines = capture.lines();
        assert!(
            lines.iter().any(|line| line.contains("code=panic")),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .all(|line| !line.contains("opaque-panic-bytes-9f3a")),
            "{lines:?}"
        );
    }

    #[test]
    fn teams_library_subsystem_is_the_target_crate_name() {
        let _log = RustLogGuard::set(None);
        let capture = install_capture();
        install_teams_log();
        log::warn!(target: "xbabel_teams::org_call", "teams ice agent warned");
        log::warn!(target: "libwebrtc::peer_connection", "webrtc agent warned");
        let lines = capture.lines();
        assert_eq!(lines.len(), 2, "{lines:?}");
        let teams = lines[0].split_once(' ').expect("timestamp").1;
        let webrtc = lines[1].split_once(' ').expect("timestamp").1;
        assert_eq!(teams, "warn xbabel_teams \"teams ice agent warned\"");
        assert_eq!(webrtc, "warn libwebrtc \"webrtc agent warned\"");
    }

    #[test]
    fn rust_log_libwebrtc_debug_raises_only_that_crate() {
        let _log = RustLogGuard::set(Some("libwebrtc=debug"));
        let capture = install_capture();
        install_teams_log();
        log::debug!(target: "libwebrtc::peer_connection", "webrtc debug detail");
        log::debug!(target: "xbabel_teams::org_call", "teams debug detail");
        let lines = capture.lines();
        assert!(
            lines
                .iter()
                .any(|line| line.contains("\"webrtc debug detail\"")),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .all(|line| !line.contains("teams debug detail")),
            "{lines:?}"
        );
    }

    #[test]
    fn rust_log_xbabel_teams_debug_hides_libwebrtc() {
        let _log = RustLogGuard::set(Some("xbabel_teams=debug"));
        let capture = install_capture();
        install_teams_log();
        log::debug!(target: "xbabel_teams::org_call", "teams debug detail");
        log::debug!(target: "libwebrtc::peer_connection", "webrtc debug detail");
        let lines = capture.lines();
        assert!(
            lines
                .iter()
                .any(|line| line.contains("\"teams debug detail\"")),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .all(|line| !line.contains("webrtc debug detail")),
            "{lines:?}"
        );
    }

    #[test]
    fn teams_library_warn_is_a_diagnostic_event_at_the_default_floor() {
        let _log = RustLogGuard::set(None);
        let capture = install_capture();
        install_teams_log();
        log::warn!(target: "calling", "teams ice agent warned");
        let lines = capture.lines();
        assert_eq!(lines.len(), 1, "{lines:?}");
        let rest = lines[0].split_once(' ').expect("timestamp").1;
        assert_eq!(rest, "warn calling \"teams ice agent warned\"");
    }

    #[test]
    fn teams_library_debug_is_absent_at_the_default_floor() {
        let _log = RustLogGuard::set(None);
        let capture = install_capture();
        install_teams_log();
        log::warn!(target: "calling", "teams ice agent warned");
        log::debug!(target: "calling", "teams webrtc debug detail");
        let lines = capture.lines();
        assert!(
            lines
                .iter()
                .any(|line| line.contains("\"teams ice agent warned\"")),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .all(|line| !line.contains("teams webrtc debug detail")),
            "{lines:?}"
        );
    }

    #[test]
    fn overlapping_tests_read_only_their_own_capture() {
        let real_log = hub_diagnostics_log();
        let real_before = std::fs::metadata(&real_log)
            .ok()
            .map(|meta| (meta.len(), meta.modified().ok()));
        let temp = std::env::temp_dir().join(format!(
            "xbabel-diag-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp).expect("temp capture dir");
        let _xdg = EnvGuard::set("XDG_DATA_HOME", Some(temp.to_str().expect("utf-8 temp")));

        let (left, right) = std::thread::scope(|scope| {
            let left = scope.spawn(|| capture_marker("left-capture-marker"));
            let right = scope.spawn(|| capture_marker("right-capture-marker"));
            (left.join().expect("left"), right.join().expect("right"))
        });

        assert!(
            left.iter().any(|line| line.contains("left-capture-marker")),
            "{left:?}"
        );
        assert!(
            left.iter()
                .all(|line| !line.contains("right-capture-marker")),
            "{left:?}"
        );
        assert!(
            right
                .iter()
                .any(|line| line.contains("right-capture-marker")),
            "{right:?}"
        );
        assert!(
            right
                .iter()
                .all(|line| !line.contains("left-capture-marker")),
            "{right:?}"
        );
        assert!(
            !temp.join("xbabel").exists(),
            "opened {}",
            temp.join("xbabel").display()
        );
        assert!(!temp.join("diagnostics.log").exists());
        let real_after = std::fs::metadata(&real_log)
            .ok()
            .map(|meta| (meta.len(), meta.modified().ok()));
        assert_eq!(real_before, real_after);
        std::fs::remove_dir_all(&temp).ok();
    }

    #[test]
    fn install_in_an_existing_directory_creates_diagnostics_log() {
        let _lock = lock_file_install();
        let dir = unique_temp_dir("install-existing");
        std::fs::create_dir_all(&dir).expect("temp dir");
        install_in(&dir);
        assert!(
            dir.join("diagnostics.log").is_file(),
            "missing {}",
            dir.join("diagnostics.log").display()
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn install_creates_a_missing_directory() {
        let _lock = lock_file_install();
        let dir = unique_temp_dir("install-missing");
        assert!(!dir.exists(), "temp dir already existed");
        install_in(&dir);
        assert!(dir.is_dir(), "missing directory {}", dir.display());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn second_install_in_the_same_directory_keeps_the_earlier_line() {
        let _lock = lock_file_install();
        let _log = RustLogGuard::set(None);
        let dir = unique_temp_dir("install-again");
        std::fs::create_dir_all(&dir).expect("temp dir");
        install_in(&dir);
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: "earlier sync broke".to_string(),
            code: Some("sync_break".to_string()),
            provider: None,
            account: None,
            host: None,
        });
        install_in(&dir);
        let text = std::fs::read_to_string(dir.join("diagnostics.log")).expect("read log");
        assert!(text.contains("\"earlier sync broke\""), "{text}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn created_diagnostics_files_are_owner_read_write_only() {
        let _lock = lock_file_install();
        let dir = unique_temp_dir("install-mode");
        std::fs::create_dir_all(&dir).expect("temp dir");
        install_in(&dir);
        let mode = std::fs::metadata(dir.join("diagnostics.log"))
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "mode {mode:o}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn short_lines_rotate_before_a_file_passes_one_megabyte() {
        let _lock = lock_file_install();
        let _log = RustLogGuard::set(None);
        let dir = unique_temp_dir("install-cap");
        std::fs::create_dir_all(&dir).expect("temp dir");
        install_in(&dir);
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: sized_marker("cap-line-a", 700_000),
            code: None,
            provider: None,
            account: None,
            host: None,
        });
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: sized_marker("cap-line-b", 700_000),
            code: None,
            provider: None,
            account: None,
            host: None,
        });
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: sized_marker("cap-line-c", 700_000),
            code: None,
            provider: None,
            account: None,
            host: None,
        });
        let files = std::fs::read_dir(&dir)
            .expect("read dir")
            .map(|entry| entry.expect("entry").path())
            .filter(|path| path.is_file())
            .collect::<Vec<_>>();
        for path in &files {
            let bytes = std::fs::read(path).expect("read log");
            assert!(
                bytes.len() <= 1024 * 1024,
                "{} is {} bytes",
                path.display(),
                bytes.len()
            );
            let text = String::from_utf8(bytes).expect("utf8 log");
            let physical = text.lines().count();
            let markers = ["cap-line-a", "cap-line-b", "cap-line-c"]
                .into_iter()
                .filter(|marker| text.contains(marker))
                .count();
            assert_eq!(
                physical,
                markers,
                "an event was split across lines in {}: {text}",
                path.display()
            );
        }
        let joined = files
            .iter()
            .map(|path| std::fs::read_to_string(path).expect("reread"))
            .collect::<String>();
        for marker in ["cap-line-a", "cap-line-b", "cap-line-c"] {
            assert_eq!(
                joined.matches(marker).count(),
                1,
                "{marker} was split or dropped"
            );
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_line_longer_than_one_megabyte_occupies_its_file_alone() {
        let _lock = lock_file_install();
        let _log = RustLogGuard::set(None);
        let dir = unique_temp_dir("install-oversize");
        std::fs::create_dir_all(&dir).expect("temp dir");
        install_in(&dir);
        record(warn_event("before-oversize"));
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: sized_marker("oversize-line", 1_100_000),
            code: None,
            provider: None,
            account: None,
            host: None,
        });
        record(warn_event("after-oversize"));
        let files = std::fs::read_dir(&dir)
            .expect("read dir")
            .map(|entry| entry.expect("entry").path())
            .filter(|path| path.is_file())
            .collect::<Vec<_>>();
        let mut oversize_files = 0;
        for path in &files {
            let text = std::fs::read_to_string(path).expect("read log");
            let owns_oversize = text.contains("oversize-line");
            if owns_oversize {
                oversize_files += 1;
                assert_eq!(
                    text.lines().count(),
                    1,
                    "oversize event shared or split in {}",
                    path.display()
                );
                assert!(
                    !text.contains("before-oversize") && !text.contains("after-oversize"),
                    "oversize event did not occupy {} alone",
                    path.display()
                );
            } else {
                let len = std::fs::metadata(path).expect("metadata").len();
                assert!(len <= 1024 * 1024, "{} is {len} bytes", path.display());
            }
        }
        assert_eq!(oversize_files, 1, "oversize event was split across files");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn rotation_keeps_at_most_five_one_megabyte_files_with_newest_line_current() {
        let _lock = lock_file_install();
        let _log = RustLogGuard::set(None);
        let dir = unique_temp_dir("install-rotate");
        std::fs::create_dir_all(&dir).expect("temp dir");
        install_in(&dir);
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: padded_marker("oldest-rotation-marker"),
            code: None,
            provider: None,
            account: None,
            host: None,
        });
        for index in 1..13 {
            record(DiagnosticEvent {
                level: DiagnosticLevel::Warn,
                subsystem: "xbabel_core",
                message: padded_marker(&format!("rotation-body-{index}")),
                code: None,
                provider: None,
                account: None,
                host: None,
            });
        }
        record(DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: padded_marker("newest-rotation-marker"),
            code: None,
            provider: None,
            account: None,
            host: None,
        });
        let files = std::fs::read_dir(&dir)
            .expect("read dir")
            .map(|entry| entry.expect("entry").path())
            .filter(|path| path.is_file())
            .collect::<Vec<_>>();
        assert!(
            files.len() <= 5,
            "expected at most five log files, found {}",
            files.len()
        );
        let mut saw_large = false;
        for path in &files {
            let len = std::fs::metadata(path).expect("metadata").len();
            assert!(len <= 1024 * 1024, "{} is {len} bytes", path.display());
            if len > 512 * 1024 {
                saw_large = true;
            }
        }
        assert!(saw_large, "rotation cut files far below 1 MB");
        let current = std::fs::read_to_string(dir.join("diagnostics.log")).expect("current log");
        assert!(
            current.contains("newest-rotation-marker"),
            "newest line missing from diagnostics.log: {current}"
        );
        for path in &files {
            let text = std::fs::read_to_string(path).expect("read rotated log");
            assert!(
                !text.contains("oldest-rotation-marker"),
                "oldest line still in {}",
                path.display()
            );
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn kept_line_is_also_written_to_stderr_when_a_terminal_is_attached() {
        let _lock = lock_file_install();
        let _log = RustLogGuard::set(None);
        let mut stderr = CapturedStderr::terminal();
        let dir = unique_temp_dir("install-tty");
        std::fs::create_dir_all(&dir).expect("temp dir");
        install_in(&dir);
        record(warn_event("terminal sync broke"));
        let file = std::fs::read_to_string(dir.join("diagnostics.log")).expect("log");
        let line = file.lines().next().expect("file line");
        let mirrored = stderr.contents().replace('\r', "");
        assert!(
            mirrored.contains(line),
            "stderr {mirrored:?} does not contain {line}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn kept_line_stays_in_the_file_when_no_terminal_is_attached() {
        let _lock = lock_file_install();
        let _log = RustLogGuard::set(None);
        let mut stderr = CapturedStderr::detached();
        let dir = unique_temp_dir("install-notty");
        std::fs::create_dir_all(&dir).expect("temp dir");
        install_in(&dir);
        record(warn_event("quiet sync broke"));
        let file = std::fs::read_to_string(dir.join("diagnostics.log")).expect("log");
        assert!(file.contains("\"quiet sync broke\""), "{file}");
        let mirrored = stderr.contents();
        assert!(
            !mirrored.contains("quiet sync broke"),
            "stderr also had the line: {mirrored:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn install_still_succeeds_when_the_log_cannot_be_created() {
        let _lock = lock_file_install();
        let _log = RustLogGuard::set(None);
        let mut stderr = CapturedStderr::detached();
        let dir = unique_temp_dir("install-blocked");
        std::fs::create_dir_all(&dir).expect("temp dir");
        let blocked = dir.join("not-a-directory");
        std::fs::write(&blocked, "blocked").expect("blocker");
        install_in(&blocked);
        record(warn_event("kept-after-create-failure-one"));
        record(warn_event("kept-after-create-failure-two"));
        let mirrored = stderr.contents().replace('\r', "");
        assert_eq!(
            mirrored.matches("could not create diagnostics.log").count(),
            1,
            "{mirrored}"
        );
        assert!(
            mirrored.contains("kept-after-create-failure-one"),
            "{mirrored}"
        );
        assert!(
            mirrored.contains("kept-after-create-failure-two"),
            "{mirrored}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    fn warn_event(message: &str) -> DiagnosticEvent {
        DiagnosticEvent {
            level: DiagnosticLevel::Warn,
            subsystem: "xbabel_core",
            message: message.to_string(),
            code: Some("sync_break".to_string()),
            provider: None,
            account: None,
            host: None,
        }
    }

    fn sized_marker(marker: &str, len: usize) -> String {
        let mut message = String::with_capacity(len);
        message.push_str(marker);
        message.push(' ');
        while message.len() < len {
            message.push('m');
        }
        message
    }

    fn padded_marker(marker: &str) -> String {
        sized_marker(marker, 400_000)
    }

    fn unique_temp_dir(label: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "xbabel-diag-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ))
    }

    fn capture_marker(marker: &str) -> Vec<String> {
        let capture = install_capture();
        record(DiagnosticEvent {
            level: DiagnosticLevel::Error,
            subsystem: "xbabel_core",
            message: marker.to_string(),
            code: Some("sync_break".to_string()),
            provider: None,
            account: None,
            host: None,
        });
        capture.lines()
    }

    fn hub_diagnostics_log() -> std::path::PathBuf {
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(std::path::PathBuf::from)
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| {
                std::path::PathBuf::from(std::env::var_os("HOME").expect("HOME"))
                    .join(".local")
                    .join("share")
            });
        base.join("xbabel").join("diagnostics.log")
    }

    struct EnvGuard {
        key: &'static str,
        previous: Option<std::ffi::OsString>,
    }

    impl EnvGuard {
        fn set(key: &'static str, value: Option<&str>) -> Self {
            let previous = std::env::var_os(key);
            apply_env(key, value);
            Self { key, previous }
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            match self.previous.take() {
                Some(value) => unsafe { std::env::set_var(self.key, value) },
                None => unsafe { std::env::remove_var(self.key) },
            }
        }
    }

    fn apply_env(key: &str, value: Option<&str>) {
        // SAFETY: tests in this module do not run this key concurrently with other writers.
        match value {
            Some(value) => unsafe { std::env::set_var(key, value) },
            None => unsafe { std::env::remove_var(key) },
        }
    }
}
