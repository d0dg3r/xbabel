use super::*;

pub(crate) mod link_handover;

/// Which process command is running after the diagnostic stream is installed.
#[derive(Clone, Copy)]
pub(crate) enum ProcessCommand {
    Check,
    Mcp,
    Hub,
}

/// The system language code from the locale variables, empty when none is set.
pub(crate) fn system_language_code() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(|key| std::env::var(key).ok())
        .filter(|value| !value.is_empty())
        .unwrap_or_default()
}

/// Install the diagnostic file, stderr mirror, panic hook, and Teams log bridge,
/// then start Providers. The directory is the one that contains `hub.sqlite`.
/// A `--check` or `--mcp` failure is an error **DiagnosticEvent** without the foreign text.
pub(crate) fn start_process(
    data_dir: &std::path::Path,
    command: ProcessCommand,
    start_providers: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let rust_log = std::env::var("RUST_LOG").ok();
    start_process_with(data_dir, rust_log.as_deref(), command, start_providers)
}

/// The interactive **Hub**: like [`start_process`], but a refused start (another **Hub** holds
/// the data directory) prints its reason and exits with status 1 instead of panicking. A start
/// with an `msteams:` link gives it to the running **Hub** and ends.
pub(crate) fn start_hub_process(
    data_dir: &std::path::Path,
    start_providers: impl FnOnce() -> Result<(), String>,
) {
    let link = link_handover::link_argument(std::env::args());
    if link
        .as_deref()
        .is_some_and(|link| link_handover::hand_over(data_dir, link))
    {
        return;
    }
    let start = || {
        link_handover::serve(data_dir, link);
        start_providers()
    };
    if let Err(err) = start_process(data_dir, ProcessCommand::Hub, start) {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

/// Like [`start_process`], with `rust_log` as the filter instead of the process `RUST_LOG`.
fn start_process_with(
    data_dir: &std::path::Path,
    rust_log: Option<&str>,
    command: ProcessCommand,
    start_providers: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    xbabel_core::diagnostics::install_in_with(data_dir, rust_log);
    xbabel_core::diagnostics::install_panic_hook();
    xbabel_core::diagnostics::install_teams_log();
    // One interactive Hub per data directory, taken before the cache is opened and held until
    // the Hub quits. `--check` and `--mcp` run beside a Hub.
    let _instance = match command {
        ProcessCommand::Hub => Some(xbabel_store::HubInstanceLock::acquire(data_dir).map_err(
            |err| {
                record_already_running();
                format!(
                    "xbabel is already running for {}: {err}",
                    data_dir.display()
                )
            },
        )?),
        ProcessCommand::Check | ProcessCommand::Mcp => None,
    };
    let result = start_providers();
    if result.is_err() {
        record_command_failure(command);
    }
    result
}

fn command_event(command: ProcessCommand) -> Option<(&'static str, &'static str)> {
    match command {
        ProcessCommand::Check => Some(("check failed", "check")),
        ProcessCommand::Mcp => Some(("mcp failed", "mcp")),
        ProcessCommand::Hub => None,
    }
}

fn record_already_running() {
    xbabel_core::diagnostics::record(xbabel_core::diagnostics::DiagnosticEvent {
        level: xbabel_core::diagnostics::DiagnosticLevel::Error,
        subsystem: "xbabel_app",
        message: "another Hub already runs on this data directory".to_string(),
        provider: None,
        account: None,
        host: None,
        code: Some("already-running".to_string()),
    });
}

fn record_command_failure(command: ProcessCommand) {
    let Some((message, code)) = command_event(command) else {
        return;
    };
    xbabel_core::diagnostics::record(xbabel_core::diagnostics::DiagnosticEvent {
        level: xbabel_core::diagnostics::DiagnosticLevel::Error,
        subsystem: "xbabel_app",
        message: message.to_string(),
        provider: None,
        account: None,
        host: None,
        code: Some(code.to_string()),
    });
}

/// Resolve paths and run `--check` or `--mcp`. A resolve failure is still an error
/// **DiagnosticEvent** whose message and code are ours. The foreign error is not printed.
pub(crate) fn run_process_command(
    resolved: Result<XdgPaths, xbabel_store::StoreError>,
    command: ProcessCommand,
    start_providers: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let rust_log = std::env::var("RUST_LOG").ok();
    run_process_command_with(resolved, rust_log.as_deref(), command, start_providers)
}

/// Like [`run_process_command`], with `rust_log` as the filter instead of the process `RUST_LOG`.
fn run_process_command_with(
    resolved: Result<XdgPaths, xbabel_store::StoreError>,
    rust_log: Option<&str>,
    command: ProcessCommand,
    start_providers: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let paths = match resolved {
        Ok(paths) => paths,
        Err(_) => {
            record_command_failure(command);
            let message = command_event(command)
                .map(|(message, _)| message)
                .unwrap_or("start failed");
            return Err(message.to_string());
        }
    };
    let data_dir = paths
        .sqlite_db
        .parent()
        .expect("local data directory")
        .to_path_buf();
    start_process_with(&data_dir, rust_log, command, start_providers)
}

pub(crate) fn exit_unless(result: Result<(), String>) {
    if result.is_err() {
        std::process::exit(1);
    }
}

pub(crate) fn run_check() -> Result<(), String> {
    let paths = XdgPaths::resolve().map_err(|e| e.to_string())?;
    let config = load_config(&paths.config_file).map_err(|e| e.to_string())?;
    let store = SqliteHubStore::open_in_memory().map_err(|e| e.to_string())?;
    let mut hub = HubController::boot_with_secrets(
        config,
        None,
        Box::new(store),
        Box::new(OsKeyringSecretStore),
    )
    .map_err(|e| e.to_string())?;
    hub.resolve_interface_language(&system_language_code());
    hub.open_hub(HubOpenMode::Check);
    let _ = hub.secrets();
    println!(
        "xbabel --check OK | config={} | db={} | sources={} | cached_events={}",
        paths.config_file.display(),
        paths.sqlite_db.display(),
        hub.config().calendar_sources.len(),
        hub.visible_events().len()
    );
    Ok(())
}

pub(crate) fn run_mcp() -> Result<(), String> {
    let paths = XdgPaths::resolve().map_err(|e| e.to_string())?;
    let config = load_config(&paths.config_file).map_err(|e| e.to_string())?;
    if !config.babelfish.enabled {
        return Err("Babelfish ist deaktiviert (Settings). MCP startet nicht.".into());
    }
    if let Some(parent) = paths.sqlite_db.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let store = SqliteHubStore::open(&paths.sqlite_db).map_err(|e| e.to_string())?;
    // Mirror Hub boot defaults for the active Context (filter is not persisted yet).
    let mut hub = HubController::boot(
        config.clone(),
        Box::new(SqliteHubStore::open_in_memory().map_err(|e| e.to_string())?),
    )
    .map_err(|e| e.to_string())?;
    hub.open_hub(HubOpenMode::Mcp);
    let selected = babelfish::mcp_selected_context(hub.context_filter());
    xbabel_babelfish::mcp::run_stdio_mcp(config, store, selected).map_err(|e| e.to_string())
}

#[cfg(test)]
mod process_start_tests {
    use super::{
        ProcessCommand, run_process_command, run_process_command_with, start_process_with,
    };
    use std::sync::Mutex;
    use xbabel_core::diagnostics::test_stderr::CapturedStderr;
    use xbabel_store::XdgPaths;

    static START_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn process_start_installs_the_stream_before_a_provider_starts() {
        let _lock = START_LOCK.lock().expect("start lock");
        let dir = tempfile::tempdir().expect("temp dir");
        let mut stderr = CapturedStderr::terminal();
        start_process_with(dir.path(), None, ProcessCommand::Hub, || {
            log::warn!(target: "calling", "teams ice agent warned");
            let panicked = std::panic::catch_unwind(|| panic!("provider-start-panic"));
            assert!(panicked.is_err(), "panic was swallowed");
            Ok(())
        })
        .expect("hub start");
        let file = std::fs::read_to_string(dir.path().join("diagnostics.log")).expect("log");
        assert!(
            file.contains("warn calling \"teams ice agent warned\""),
            "{file}"
        );
        assert!(
            file.contains("error panic \"provider-start-panic\""),
            "{file}"
        );
        let mirrored = stderr.contents().replace('\r', "");
        assert!(
            mirrored.contains("warn calling \"teams ice agent warned\""),
            "{mirrored}"
        );
        assert!(
            mirrored.contains("error panic \"provider-start-panic\""),
            "{mirrored}"
        );
    }

    #[test]
    fn check_records_a_fixed_error_when_xdg_resolve_fails() {
        let _lock = START_LOCK.lock().expect("start lock");
        let _log = RustLogGuard::clear();
        xbabel_core::diagnostics::clear_installed_for_test();
        let mut stderr = CapturedStderr::terminal();
        let err = run_process_command(
            Err(xbabel_store::StoreError::new(
                "unable to resolve XDG project directories /home/s3cret",
            )),
            ProcessCommand::Check,
            || panic!("providers started after resolve failed"),
        );
        assert_eq!(err.expect_err("check should fail"), "check failed");
        let mirrored = stderr.contents().replace('\r', "");
        assert!(
            mirrored.contains("error xbabel_app \"check failed\" code=check"),
            "{mirrored}"
        );
        assert!(!mirrored.contains("s3cret"), "{mirrored}");
        assert!(!mirrored.contains("unable to resolve"), "{mirrored}");
    }

    #[test]
    fn mcp_records_a_fixed_error_when_xdg_resolve_fails() {
        let _lock = START_LOCK.lock().expect("start lock");
        let _log = RustLogGuard::clear();
        xbabel_core::diagnostics::clear_installed_for_test();
        let mut stderr = CapturedStderr::terminal();
        let err = run_process_command(
            Err(xbabel_store::StoreError::new(
                "unable to resolve XDG project directories /home/s3cret",
            )),
            ProcessCommand::Mcp,
            || panic!("providers started after resolve failed"),
        );
        assert_eq!(err.expect_err("mcp should fail"), "mcp failed");
        let mirrored = stderr.contents().replace('\r', "");
        assert!(
            mirrored.contains("error xbabel_app \"mcp failed\" code=mcp"),
            "{mirrored}"
        );
        assert!(!mirrored.contains("s3cret"), "{mirrored}");
        assert!(!mirrored.contains("unable to resolve"), "{mirrored}");
    }

    #[test]
    fn check_failure_keeps_the_foreign_error_off_stderr() {
        let _lock = START_LOCK.lock().expect("start lock");
        let dir = tempfile::tempdir().expect("temp dir");
        let paths = XdgPaths {
            config_file: dir.path().join("config.toml"),
            sqlite_db: dir.path().join("hub.sqlite"),
            profiles_dir: dir.path().join("profiles"),
        };
        let mut stderr = CapturedStderr::terminal();
        let err = run_process_command_with(Ok(paths), None, ProcessCommand::Check, || {
            Err("https://user:s3cret@calendar.example/config".into())
        });
        assert!(err.is_err(), "check failure was swallowed");
        let mirrored = stderr.contents().replace('\r', "");
        assert!(
            mirrored.contains("error xbabel_app \"check failed\" code=check"),
            "{mirrored}"
        );
        assert!(!mirrored.contains("s3cret"), "{mirrored}");
    }

    #[test]
    fn a_second_hub_start_on_a_locked_data_directory_fails_before_providers_start() {
        let _lock = START_LOCK.lock().expect("start lock");
        let dir = tempfile::tempdir().expect("temp dir");
        let first = xbabel_store::HubInstanceLock::acquire(dir.path()).expect("first Hub");
        let err = start_process_with(dir.path(), None, ProcessCommand::Hub, || {
            panic!("providers started on a locked data directory")
        });
        assert!(err.is_err(), "the second Hub started");
        let file = std::fs::read_to_string(dir.path().join("diagnostics.log")).expect("log");
        assert!(
            file.lines()
                .any(|line| line.contains("error xbabel_app")
                    && line.contains("code=already-running")),
            "{file}"
        );
        drop(first);
    }

    #[test]
    fn check_command_failure_is_an_error_diagnostic_event() {
        let _lock = START_LOCK.lock().expect("start lock");
        let dir = tempfile::tempdir().expect("temp dir");
        let err = start_process_with(dir.path(), None, ProcessCommand::Check, || {
            Err("https://user:s3cret@calendar.example/config".into())
        });
        assert!(err.is_err(), "check failure was swallowed");
        let file = std::fs::read_to_string(dir.path().join("diagnostics.log")).expect("log");
        let rest = file
            .lines()
            .next()
            .expect("line")
            .split_once(' ')
            .expect("timestamp")
            .1;
        assert_eq!(rest, "error xbabel_app \"check failed\" code=check");
        assert!(!file.contains("s3cret"), "{file}");
    }

    #[test]
    fn mcp_command_failure_is_an_error_diagnostic_event() {
        let _lock = START_LOCK.lock().expect("start lock");
        let dir = tempfile::tempdir().expect("temp dir");
        let err = start_process_with(dir.path(), None, ProcessCommand::Mcp, || {
            Err("https://user:s3cret@calendar.example/mcp".into())
        });
        assert!(err.is_err(), "mcp failure was swallowed");
        let file = std::fs::read_to_string(dir.path().join("diagnostics.log")).expect("log");
        let rest = file
            .lines()
            .next()
            .expect("line")
            .split_once(' ')
            .expect("timestamp")
            .1;
        assert_eq!(rest, "error xbabel_app \"mcp failed\" code=mcp");
        assert!(!file.contains("s3cret"), "{file}");
    }

    #[test]
    fn process_start_takes_its_filter_as_an_argument() {
        let _lock = START_LOCK.lock().expect("start lock");
        let dir = tempfile::tempdir().expect("temp dir");
        let err = start_process_with(dir.path(), Some("off"), ProcessCommand::Check, || {
            Err("check broke".into())
        });
        assert!(err.is_err(), "check failure was swallowed");
        let file = std::fs::read_to_string(dir.path().join("diagnostics.log")).unwrap_or_default();
        assert!(!file.contains("check failed"), "RUST_LOG=off kept: {file}");
    }

    #[test]
    fn mcp_listening_banner_stays_the_stdio_line() {
        let _lock = START_LOCK.lock().expect("start lock");
        let dir = tempfile::tempdir().expect("temp dir");
        let started = start_process_with(dir.path(), None, ProcessCommand::Mcp, || Ok(()));
        assert!(started.is_ok(), "mcp start failed");
        let file = std::fs::read_to_string(dir.path().join("diagnostics.log")).unwrap_or_default();
        assert!(
            !file.contains("listening"),
            "banner was recorded as a DiagnosticEvent: {file}"
        );
        assert_eq!(
            xbabel_babelfish::mcp::listening_banner(),
            "xbabel --mcp: listening on stdio (Content-Length, draft-only)"
        );
    }

    #[test]
    fn process_start_adds_no_diagnostic_field_or_catalog_string() {
        let _lock = START_LOCK.lock().expect("start lock");
        let dir = tempfile::tempdir().expect("temp dir");
        let saved = dir.path().join("config.toml");
        xbabel_store::save_config(&saved, &xbabel_store::HubConfig::default()).expect("save");
        let saved_text = std::fs::read_to_string(&saved).expect("read config");
        assert!(
            !saved_text.to_ascii_lowercase().contains("diagnos"),
            "{saved_text}"
        );
        start_process_with(dir.path(), None, ProcessCommand::Hub, || Ok(())).expect("start");
        for source in [
            concat!(
                include_str!("controller/interface_language/mod.rs"),
                include_str!("controller/interface_language/copy_google.rs"),
                include_str!("controller/interface_language/copy_chat_accounts.rs"),
                include_str!("controller/interface_language/copy_calendar.rs"),
                include_str!("controller/interface_language/copy_teams.rs"),
                include_str!("controller/interface_language/copy_hub.rs"),
                include_str!("controller/interface_language/copy_hub_2.rs"),
                include_str!("controller/interface_language/copy_hub_3.rs"),
            ),
            include_str!("controller/settings_areas.rs"),
            concat!(
                include_str!("ui_settings/mod.rs"),
                include_str!("ui_settings/accounts.rs"),
                include_str!("ui_settings/onboarding.rs"),
                include_str!("ui_settings/backup.rs"),
                include_str!("ui_settings/pages.rs"),
                include_str!("ui_settings/studio.rs"),
                include_str!("ui_settings/studio_cards.rs"),
            ),
        ] {
            assert!(
                !source.to_ascii_lowercase().contains("diagnos"),
                "diagnostic copy in Settings or the InterfaceLanguage catalog"
            );
        }
    }

    struct RustLogGuard {
        previous: Option<String>,
    }

    impl RustLogGuard {
        /// The resolve-failure tests record before any file is installed; that stderr path reads the process `RUST_LOG`.
        fn clear() -> Self {
            let previous = std::env::var("RUST_LOG").ok();
            // SAFETY: this test holds `START_LOCK` for the whole install.
            unsafe { std::env::remove_var("RUST_LOG") };
            Self { previous }
        }
    }

    impl Drop for RustLogGuard {
        fn drop(&mut self) {
            // SAFETY: this test holds `START_LOCK` until the guard drops.
            unsafe {
                match self.previous.take() {
                    Some(value) => std::env::set_var("RUST_LOG", value),
                    None => std::env::remove_var("RUST_LOG"),
                }
            }
        }
    }
}
