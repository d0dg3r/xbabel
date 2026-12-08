use super::test_stderr::CapturedStderr;
use super::*;
use std::os::unix::fs::PermissionsExt;
use std::sync::Mutex;

static RUST_LOG_LOCK: Mutex<()> = Mutex::new(());
static FILE_INSTALL_LOCK: Mutex<()> = Mutex::new(());

fn lock_file_install() -> std::sync::MutexGuard<'static, ()> {
    FILE_INSTALL_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

struct RustLogGuard {
    previous: Option<String>,
    _lock: std::sync::MutexGuard<'static, ()>,
}

impl RustLogGuard {
    fn set(value: Option<&str>) -> Self {
        let _lock = RUST_LOG_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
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
    // Only the file sink and its tests read `RUST_LOG`; captures take their filter as an argument.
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
            "https://user:s3cret@calendar.example:8443/cal/path?token=abc&cookie=xyz".to_string(),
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
            http_url: Some("https://user:s3cret@evil.example/inbox?access_token=abc".to_string()),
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
    let capture = install_capture_with("debug");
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
fn a_capture_ignores_the_process_rust_log() {
    let _log = RustLogGuard::set(Some("off"));
    let capture = install_capture();
    record(warn_event("capture-keeps-the-default-floor"));
    let lines = capture.lines();
    assert_eq!(lines.len(), 1, "{lines:?}");
}

#[test]
fn unset_rust_log_keeps_warn_and_drops_info_and_debug() {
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
    let capture = install_capture_with("xbabel_teams=debug");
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
    let capture = install_capture_with("error");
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
    let capture = install_capture_with("off");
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
    let capture = install_capture_with("libwebrtc=debug");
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
    let capture = install_capture_with("xbabel_teams=debug");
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
    let dir = unique_temp_dir("install-again");
    std::fs::create_dir_all(&dir).expect("temp dir");
    install_in_with(&dir, None);
    record(DiagnosticEvent {
        level: DiagnosticLevel::Warn,
        subsystem: "xbabel_core",
        message: "earlier sync broke".to_string(),
        code: Some("sync_break".to_string()),
        provider: None,
        account: None,
        host: None,
    });
    install_in_with(&dir, None);
    let text = std::fs::read_to_string(dir.join("diagnostics.log")).expect("read log");
    assert!(text.contains("\"earlier sync broke\""), "{text}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_file_sink_reads_rust_log_from_the_environment() {
    let _lock = lock_file_install();
    let _log = RustLogGuard::set(Some("error"));
    let dir = unique_temp_dir("env-filter");
    install_in(&dir);
    record(warn_event("file-sink-warn-below-error"));
    let text = std::fs::read_to_string(dir.join("diagnostics.log")).unwrap_or_default();
    assert!(!text.contains("file-sink-warn-below-error"), "{text}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_file_sink_takes_its_filter_as_an_argument() {
    let _lock = lock_file_install();
    let dir = unique_temp_dir("arg-filter");
    install_in_with(&dir, Some("error"));
    record(warn_event("file-sink-arg-warn-below-error"));
    let text = std::fs::read_to_string(dir.join("diagnostics.log")).unwrap_or_default();
    assert!(!text.contains("file-sink-arg-warn-below-error"), "{text}");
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
    let dir = unique_temp_dir("install-cap");
    std::fs::create_dir_all(&dir).expect("temp dir");
    install_in_with(&dir, None);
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
    let dir = unique_temp_dir("install-oversize");
    std::fs::create_dir_all(&dir).expect("temp dir");
    install_in_with(&dir, None);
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
    let dir = unique_temp_dir("install-rotate");
    std::fs::create_dir_all(&dir).expect("temp dir");
    install_in_with(&dir, None);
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
    let mut stderr = CapturedStderr::terminal();
    let dir = unique_temp_dir("install-tty");
    std::fs::create_dir_all(&dir).expect("temp dir");
    install_in_with(&dir, None);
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
    let mut stderr = CapturedStderr::detached();
    let dir = unique_temp_dir("install-notty");
    std::fs::create_dir_all(&dir).expect("temp dir");
    install_in_with(&dir, None);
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
    let mut stderr = CapturedStderr::detached();
    let dir = unique_temp_dir("install-blocked");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let blocked = dir.join("not-a-directory");
    std::fs::write(&blocked, "blocked").expect("blocker");
    install_in_with(&blocked, None);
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
