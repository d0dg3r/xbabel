//! **StartNotice**s: what the start could not use as it was, shown once in the shell status line.

use super::*;
use std::path::Path;
use xbabel_store::{ConfigRecovery, RecoveredFrom, SqliteHubStore};

/// One thing the start could not use as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartProblem {
    /// `config.toml` did not parse; the **Hub** started from the backup or from defaults.
    Config(ConfigRecovery),
    /// The cache could not be opened or read; the **Hub** runs on an empty cache in memory
    /// and left the file at `path` as it was.
    Cache { path: PathBuf },
}

impl HubController {
    /// The **Hub** the shell starts from disk. It never fails on a bad file: a configuration that
    /// does not parse is moved aside (backup, then defaults), and a cache that cannot be opened
    /// or read is left as it is while the **Hub** runs on an empty cache in memory. Each such
    /// step leaves a **StartNotice**. `secrets` and `stage` are called again for the fallback.
    pub fn boot_from_disk(
        config_path: &Path,
        cache_path: &Path,
        secrets: impl Fn() -> Box<dyn SecretStore>,
        stage: impl Fn() -> Box<dyn MeetingStageController>,
    ) -> Self {
        let (config, recovery) = xbabel_store::load_config_recovering(config_path);
        let config_path = Some(config_path.to_path_buf());
        let on_disk = SqliteHubStore::open(cache_path).and_then(|store| {
            Self::boot_with_stage(
                config.clone(),
                config_path.clone(),
                Box::new(store),
                secrets(),
                stage(),
            )
        });
        let mut hub = on_disk.unwrap_or_else(|_| {
            xbabel_core::diagnostics::record(xbabel_core::diagnostics::DiagnosticEvent {
                level: xbabel_core::diagnostics::DiagnosticLevel::Error,
                subsystem: "xbabel_app",
                message: "cache unusable, running on memory".to_string(),
                provider: None,
                account: None,
                code: Some("cache-fallback".to_string()),
                host: None,
            });
            let memory = SqliteHubStore::open_in_memory().expect("an in-memory cache opens");
            let mut hub =
                Self::boot_with_stage(config, config_path, Box::new(memory), secrets(), stage())
                    .expect("an empty cache boots");
            hub.note_start_problem(StartProblem::Cache {
                path: cache_path.to_path_buf(),
            });
            hub
        });
        if let Some(recovery) = recovery {
            xbabel_core::diagnostics::record(xbabel_core::diagnostics::DiagnosticEvent {
                level: xbabel_core::diagnostics::DiagnosticLevel::Error,
                subsystem: "xbabel_app",
                message: "config.toml unreadable, recovered".to_string(),
                provider: None,
                account: None,
                code: Some(match recovery.from {
                    RecoveredFrom::Backup(_) => "config-from-backup".to_string(),
                    RecoveredFrom::Defaults => "config-from-defaults".to_string(),
                }),
                host: None,
            });
            hub.start_problems.insert(0, StartProblem::Config(recovery));
        }
        hub
    }

    /// Remembers a start problem; its **StartNotice** is worded when the shell takes it, in the
    /// **InterfaceLanguage** resolved by then.
    pub fn note_start_problem(&mut self, problem: StartProblem) {
        self.start_problems.push(problem);
    }

    /// The next **StartNotice**, once.
    pub fn take_start_notice(&mut self) -> Option<String> {
        if self.start_problems.is_empty() {
            return None;
        }
        let problem = self.start_problems.remove(0);
        Some(self.start_notice_text(&problem))
    }

    fn start_notice_text(&self, problem: &StartProblem) -> String {
        let german = self.interface_language == InterfaceLanguage::German;
        match problem {
            StartProblem::Config(recovery) => {
                let what = match (&recovery.broken, german) {
                    (Some(moved), true) => format!(
                        "config.toml konnte nicht gelesen werden und wurde nach {} verschoben.",
                        moved.display()
                    ),
                    (Some(moved), false) => format!(
                        "config.toml could not be read and was moved to {}.",
                        moved.display()
                    ),
                    (None, true) => "config.toml konnte nicht gelesen werden.".to_string(),
                    (None, false) => "config.toml could not be read.".to_string(),
                };
                let from = match (&recovery.from, german) {
                    (RecoveredFrom::Backup(backup), true) => {
                        format!("Der Hub ist mit {} gestartet.", backup.display())
                    }
                    (RecoveredFrom::Backup(backup), false) => {
                        format!("The Hub started from {}.", backup.display())
                    }
                    (RecoveredFrom::Defaults, true) => {
                        "Der Hub ist mit Standardeinstellungen gestartet.".to_string()
                    }
                    (RecoveredFrom::Defaults, false) => {
                        "The Hub started with default settings.".to_string()
                    }
                };
                format!("{what} {from}")
            }
            StartProblem::Cache { path } if german => format!(
                "Der Cache {} konnte nicht geöffnet werden. Der Hub läuft bis zum Neustart mit \
                 leerem Cache; die Datei bleibt unverändert.",
                path.display()
            ),
            StartProblem::Cache { path } => format!(
                "The cache {} could not be opened. The Hub runs on an empty cache until the next \
                 start; the file was left as it was.",
                path.display()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hub() -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        HubController::boot(HubConfig::default(), Box::new(store)).expect("boot")
    }

    #[test]
    fn a_config_recovered_from_the_backup_gives_one_start_notice_naming_the_moved_file() {
        let mut hub = hub();
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("language");
        hub.note_start_problem(StartProblem::Config(ConfigRecovery {
            broken: Some(PathBuf::from("/cfg/config.toml.broken-7")),
            from: RecoveredFrom::Backup(PathBuf::from("/cfg/config.toml.bak")),
        }));

        let notice = hub.take_start_notice().expect("start notice");

        assert_eq!(
            notice,
            "config.toml could not be read and was moved to /cfg/config.toml.broken-7. \
             The Hub started from /cfg/config.toml.bak."
        );
        assert_eq!(hub.take_start_notice(), None);
    }

    #[test]
    fn the_shell_tick_shows_the_start_notice_in_the_status_line_once() {
        let mut hub = hub();
        hub.set_interface_language(InterfaceLanguage::German)
            .expect("language");
        hub.note_start_problem(StartProblem::Config(ConfigRecovery {
            broken: Some(PathBuf::from("/cfg/config.toml.broken-7")),
            from: RecoveredFrom::Defaults,
        }));

        let shown = crate::ui_stage::poll_meeting_notice(&mut hub, None, 0);

        assert_eq!(
            shown.as_deref(),
            Some(
                "config.toml konnte nicht gelesen werden und wurde nach \
                 /cfg/config.toml.broken-7 verschoben. Der Hub ist mit Standardeinstellungen \
                 gestartet."
            )
        );
        assert_eq!(hub.take_start_notice(), None);
    }

    fn boot_in(dir: &std::path::Path) -> HubController {
        HubController::boot_from_disk(
            &dir.join("config.toml"),
            &dir.join("hub.sqlite"),
            || Box::new(InMemorySecretStore::default()),
            || Box::new(NoopStageController),
        )
    }

    #[test]
    fn a_cache_that_cannot_be_opened_boots_on_memory_with_a_start_notice() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cache = dir.path().join("hub.sqlite");
        std::fs::create_dir(&cache).expect("a directory in place of the cache");

        let mut hub = boot_in(dir.path());
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("language");

        let notice = hub.take_start_notice().expect("start notice");
        assert!(notice.starts_with("The cache "), "{notice}");
        assert!(notice.contains("hub.sqlite"), "{notice}");
        assert!(cache.is_dir(), "the path on disk changed");
        hub.store
            .upsert_conversation(&ConversationSummary {
                id: "ada".into(),
                account_id: AccountId("work".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("the in-memory cache takes writes");
    }

    #[test]
    fn a_config_that_does_not_parse_boots_on_defaults_with_a_start_notice() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("config.toml"), "accounts = [").expect("broken config");

        let mut hub = boot_in(dir.path());
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("language");

        let notice = hub.take_start_notice().expect("start notice");
        assert!(notice.contains("config.toml.broken-"), "{notice}");
        assert!(
            notice.ends_with("The Hub started with default settings."),
            "{notice}"
        );
        assert_eq!(hub.take_start_notice(), None);
    }

    #[test]
    fn a_healthy_disk_boots_without_a_start_notice() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut hub = boot_in(dir.path());
        assert_eq!(hub.take_start_notice(), None);
        assert!(dir.path().join("hub.sqlite").is_file());
    }
}
