//! A failed write to the cache or the configuration is never silent: it becomes an error
//! **DiagnosticEvent** and a line the shell status line shows.

use super::*;

impl HubController {
    /// Records a failed cache write named by `code` (the store method) and keeps one pending
    /// line for the shell. Gives the written value back, `None` when the write failed.
    pub(crate) fn note_store_write<T>(
        &self,
        code: &'static str,
        written: Result<T, StoreError>,
    ) -> Option<T> {
        match written {
            Ok(value) => Some(value),
            Err(err) => {
                self.note_failed_write(code, &err);
                None
            }
        }
    }

    /// Records the failed write `code` and keeps it as the pending shell line. `err` is the
    /// write's error; only the caller shows its text.
    pub(crate) fn note_failed_write(&self, code: &'static str, _err: &StoreError) {
        record_write_failure(code);
        self.store_failure.set(Some(code));
    }

    /// The line a view shows where a change could not be saved, in the active
    /// **InterfaceLanguage**. `err` is the write's own error text.
    pub fn settings_write_failed(&self, err: &dyn std::fmt::Display) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Die Änderung konnte nicht gespeichert werden: {err}")
            }
            InterfaceLanguage::English => format!("The change could not be saved: {err}"),
        }
    }

    /// The pending line about a failed write, once, in the active **InterfaceLanguage**.
    pub fn take_store_failure_notice(&mut self) -> Option<String> {
        let code = self.store_failure.take()?;
        Some(match self.interface_language {
            InterfaceLanguage::German => format!(
                "Der Hub konnte eine Änderung nicht speichern ({code}). Siehe diagnostics.log."
            ),
            InterfaceLanguage::English => {
                format!("The Hub could not save a change ({code}). See diagnostics.log.")
            }
        })
    }
}

/// One error **DiagnosticEvent** for a failed write; `code` names the store method. The
/// store's own text stays out of the log: it can carry paths and row contents.
fn record_write_failure(code: &'static str) {
    xbabel_core::diagnostics::record(xbabel_core::diagnostics::DiagnosticEvent {
        level: xbabel_core::diagnostics::DiagnosticLevel::Error,
        subsystem: "xbabel_app",
        message: "store write failed".to_string(),
        provider: None,
        account: None,
        code: Some(code.to_string()),
        host: None,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controller::tests::write_refusing_store::WriteRefusingStore;
    use std::sync::atomic::Ordering;

    #[test]
    fn a_refused_conversation_write_leaves_an_error_event_and_one_shell_line() {
        let (store, refuse) = WriteRefusingStore::new();
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("language");
        hub.cached_conversations.push(ConversationSummary {
            id: "ada".into(),
            account_id: AccountId("teams:org:1".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        let capture = xbabel_core::diagnostics::install_capture();
        refuse.store(true, Ordering::SeqCst);

        hub.note_new_message("ada", 10);

        let lines = capture.lines();
        assert!(
            lines
                .iter()
                .any(|line| line.contains("error") && line.contains("upsert_conversation")),
            "{lines:?}"
        );
        assert_eq!(
            hub.take_store_failure_notice().as_deref(),
            Some("The Hub could not save a change (upsert_conversation). See diagnostics.log.")
        );
        assert_eq!(hub.take_store_failure_notice(), None);
    }

    #[test]
    fn the_shell_tick_moves_a_failed_write_into_the_status_line() {
        let (store, refuse) = WriteRefusingStore::new();
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_interface_language(InterfaceLanguage::German)
            .expect("language");
        refuse.store(true, Ordering::SeqCst);
        let written = hub
            .store
            .mark_news_items_read(&[("feed".to_string(), "n1".to_string())]);
        hub.note_store_write("mark_news_items_read", written);

        let shown = crate::ui_stage::poll_meeting_notice(&mut hub, Some("older line".into()), 0);

        assert_eq!(
            shown.as_deref(),
            Some(
                "Der Hub konnte eine Änderung nicht speichern (mark_news_items_read). \
                 Siehe diagnostics.log."
            )
        );
    }

    #[test]
    fn a_settings_setter_whose_config_write_fails_returns_it_with_an_error_event_and_a_message() {
        let dir = tempfile::tempdir().expect("tempdir");
        let not_a_dir = dir.path().join("plain-file");
        std::fs::write(&not_a_dir, "x").expect("file");
        let store = xbabel_store::SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(not_a_dir.join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.interface_language = InterfaceLanguage::German;
        let capture = xbabel_core::diagnostics::install_capture();

        let err = hub
            .set_hub_notification_sound(!hub.config.notification_sound)
            .expect_err("the configuration cannot be written");

        let lines = capture.lines();
        assert!(
            lines
                .iter()
                .any(|line| line.contains("error") && line.contains("code=save_config")),
            "{lines:?}"
        );
        let shown = hub.settings_write_failed(&err);
        assert!(
            shown.starts_with("Die Änderung konnte nicht gespeichert werden"),
            "{shown}"
        );
    }

    #[test]
    fn ui_settings_shows_the_status_line_and_its_writes_reach_it() {
        let studio = include_str!("../ui_settings/studio.rs");
        assert!(
            studio.contains("when_some(self.stage_status.clone()"),
            "the Settings header shows no status line"
        );
        for (name, source) in [
            (
                "ui_settings/pages.rs",
                include_str!("../ui_settings/pages.rs"),
            ),
            ("ui_settings/mod.rs", include_str!("../ui_settings/mod.rs")),
            (
                "ui_settings/accounts.rs",
                include_str!("../ui_settings/accounts.rs"),
            ),
            (
                "ui_settings/studio_cards.rs",
                include_str!("../ui_settings/studio_cards.rs"),
            ),
        ] {
            assert!(
                !source.contains("let _ = this.hub.set_"),
                "{name} drops a Settings write"
            );
        }
        let pages = include_str!("../ui_settings/pages.rs");
        assert!(pages.contains("this.show_write(written)"));
        assert!(pages.contains("let written = this.hub.confirm_delete_all_transcripts();"));
    }

    #[test]
    fn a_refused_news_read_state_write_leaves_an_error_event_and_one_shell_line() {
        let (store, refuse) = WriteRefusingStore::new();
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_news_items.push(xbabel_core::NewsItem {
            feed_id: "feed".into(),
            item_id: "n1".into(),
            title: "Neu".into(),
            link: "https://news.example/n1".into(),
            excerpt: None,
            published_epoch_secs: None,
            fetched_epoch_secs: 0,
            read: false,
        });
        let capture = xbabel_core::diagnostics::install_capture();
        refuse.store(true, Ordering::SeqCst);

        assert!(hub.toggle_today_news_item_read("feed", "n1").is_err());

        let lines = capture.lines();
        assert!(
            lines
                .iter()
                .any(|line| line.contains("error") && line.contains("code=set_news_item_read")),
            "{lines:?}"
        );
        assert!(hub.take_store_failure_notice().is_some());
    }
}
