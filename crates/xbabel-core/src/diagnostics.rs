//! Secret-free **DiagnosticEvent** lines for the Hub process.

use std::cell::RefCell;
use std::rc::Rc;

/// Severity of a **DiagnosticEvent**. `warn` is the floor when `RUST_LOG` is unset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl DiagnosticLevel {
    fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Debug => "debug",
            Self::Trace => "trace",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::Error => 5,
            Self::Warn => 4,
            Self::Info => 3,
            Self::Debug => 2,
            Self::Trace => 1,
        }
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
}

struct CaptureState {
    lines: Rc<RefCell<Vec<String>>>,
    filter: Filter,
}

thread_local! {
    static CAPTURE: RefCell<Option<CaptureState>> = const { RefCell::new(None) };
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
pub fn record(event: DiagnosticEvent) {
    CAPTURE.with(|slot| {
        let state = slot.borrow();
        let Some(state) = state.as_ref() else {
            return;
        };
        if !state.filter.floor_for(event.subsystem).keeps(event.level) {
            return;
        }
        state.lines.borrow_mut().push(format_line(&event));
    });
}

/// Unset or empty `RUST_LOG` is `warn`. A bare level is the floor for every subsystem.
/// `target=level` changes that subsystem and leaves the others at the floor.
fn filter_from_env() -> Filter {
    let mut global = DiagnosticLevel::Warn;
    let mut overrides = Vec::new();
    let Ok(raw) = std::env::var("RUST_LOG") else {
        return Filter { global, overrides };
    };
    if raw.trim().is_empty() {
        return Filter { global, overrides };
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
        } else if let Some(level) = parse_level(part) {
            global = level;
        }
    }
    Filter { global, overrides }
}

fn parse_level(raw: &str) -> Option<DiagnosticLevel> {
    match raw {
        "error" => Some(DiagnosticLevel::Error),
        "warn" => Some(DiagnosticLevel::Warn),
        "info" => Some(DiagnosticLevel::Info),
        "debug" => Some(DiagnosticLevel::Debug),
        "trace" => Some(DiagnosticLevel::Trace),
        _ => None,
    }
}

fn fold_message(message: &str) -> String {
    message.replace("\r\n", " ").replace(['\n', '\r'], " ")
}

fn format_line(event: &DiagnosticEvent) -> String {
    let stamp = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ");
    let mut line = format!(
        "{stamp} {} {} \"{}\"",
        event.level.as_str(),
        event.subsystem,
        fold_message(&event.message)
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
    line.push(' ');
    line.push_str(name);
    line.push('=');
    line.push_str(value);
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static RUST_LOG_LOCK: Mutex<()> = Mutex::new(());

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
