//! Named screen states for the screenshot run: `XBABEL_SCREEN=<name>` opens one at startup.

use super::*;

impl HubController {
    /// Puts the **Hub** into the named screen state through the methods a click uses,
    /// minus their saves: the rail part uses `show_section`, which writes no launch
    /// section. No other step of a screen state reaches the config, store or keyring.
    pub fn apply_screen_state(&mut self, name: Option<&str>) {
        let Some(name) = name else {
            return;
        };
        match name {
            "calendar-day" => self.open_calendar_view(CalendarView::Day),
            "calendar-month" => self.open_calendar_view(CalendarView::Month),
            "calendar-agenda" => self.open_calendar_view(CalendarView::Agenda),
            "new-chat" => {
                self.show_section(HubSection::Chats);
                self.begin_neuer_chat();
            }
            // Form or hint is the Hub's own choice: the hint shows while no address book is on.
            "personen-form" | "personen-hint" => self.open_personen_new_entry(),
            "drafts-preview" => self.open_first_draft(),
            "settings-devices" => self.open_settings_area(SettingsArea::Devices),
            "settings-accounts" => self.open_settings_area(SettingsArea::Accounts),
            "settings-notifications" => self.open_settings_area(SettingsArea::Notifications),
            "settings-startup" => self.open_settings_area(SettingsArea::Startup),
            "settings-sync" => self.open_settings_area(SettingsArea::Sync),
            "settings-news-feeds" => self.open_settings_area(SettingsArea::NewsFeeds),
            "settings-hub" => self.open_settings_area(SettingsArea::Hub),
            "settings-babelfish" => self.open_settings_area(SettingsArea::Babelfish),
            "settings-transcription" => self.open_settings_area(SettingsArea::Transcription),
            "settings-hub-backup" => self.open_settings_area(SettingsArea::HubBackup),
            unknown => eprintln!("xbabel-screen-state unknown {unknown}; ignored"),
        }
    }

    /// The rail's Settings icon, then the area's row on the left.
    fn open_settings_area(&mut self, area: SettingsArea) {
        self.show_section(HubSection::Settings);
        if area == SettingsArea::Devices {
            let _ = self.open_devices_page();
        } else {
            self.select_settings_area(area);
        }
    }

    /// The rail's Personen icon, then `UserPlus`.
    fn open_personen_new_entry(&mut self) {
        self.show_section(HubSection::Personen);
        if !self.personen_new_entry_open() {
            self.toggle_personen_new_entry();
        }
    }

    /// The rail's Entwürfe icon, then the first row of the list.
    fn open_first_draft(&mut self) {
        self.show_section(HubSection::Drafts);
        let first = self
            .list_drafts_for_active_context()
            .ok()
            .and_then(|drafts| drafts.into_iter().next());
        if let Some(draft) = first {
            self.select_draft(Some(&draft.id));
        }
    }

    /// The rail's Kalender icon, then the view switch segment.
    fn open_calendar_view(&mut self, view: CalendarView) {
        self.show_section(HubSection::Calendar);
        self.set_calendar_view(view);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::{AddressBookSourceConfig, DraftProposal, DraftProposalKind};
    use xbabel_store::SqliteHubStore;

    fn fresh_hub() -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        HubController::boot(HubConfig::default(), Box::new(store)).expect("boot")
    }

    #[test]
    fn screen_state_calendar_day_opens_the_calendar_day_view() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("calendar-day"));
        assert_eq!(
            (hub.section(), hub.calendar_view()),
            (HubSection::Calendar, CalendarView::Day)
        );
    }

    #[test]
    fn applying_a_screen_state_writes_nothing_to_the_config() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        xbabel_store::save_config(&path, &HubConfig::default()).expect("store config");
        let stored = std::fs::read_to_string(&path).expect("read stored configuration");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.apply_screen_state(Some("calendar-day"));
        assert_eq!(
            std::fs::read_to_string(&path).expect("read configuration again"),
            stored
        );
        assert_eq!(hub.config(), &HubConfig::default());
    }

    #[test]
    fn showing_a_section_for_a_screen_state_writes_no_launch_section() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        xbabel_store::save_config(&path, &HubConfig::default()).expect("store config");
        let stored = std::fs::read_to_string(&path).expect("read stored configuration");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");

        hub.show_section(HubSection::Calendar);

        assert_eq!(hub.section(), HubSection::Calendar);
        assert_eq!(hub.config(), &HubConfig::default());
        assert_eq!(
            std::fs::read_to_string(&path).expect("read configuration again"),
            stored
        );
    }

    #[test]
    fn an_unknown_screen_state_leaves_the_hub_at_its_launch_section() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            launch_section: xbabel_core::HubLaunchSection::Calls,
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.apply_screen_state(Some("no-such-screen"));
        assert_eq!(hub.section(), HubSection::Calls);
    }

    #[test]
    fn screen_state_calendar_month_opens_the_calendar_month_view() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("calendar-month"));
        assert_eq!(
            (hub.section(), hub.calendar_view()),
            (HubSection::Calendar, CalendarView::Month)
        );
    }

    #[test]
    fn screen_state_calendar_agenda_opens_the_calendar_agenda_view() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("calendar-agenda"));
        assert_eq!(
            (hub.section(), hub.calendar_view()),
            (HubSection::Calendar, CalendarView::Agenda)
        );
    }

    #[test]
    fn screen_state_new_chat_opens_the_new_chat_card_on_chats() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("new-chat"));
        assert_eq!(
            (hub.section(), hub.neuer_chat_card_open()),
            (HubSection::Chats, true)
        );
    }

    #[test]
    fn screen_state_drafts_preview_opens_drafts_on_the_first_draft() {
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        for (id, body) in [
            ("draft-a", "Antwort an Anna"),
            ("draft-b", "Antwort an Eva"),
        ] {
            xbabel_store::DraftStore::create_draft(
                &mut store,
                &DraftProposal {
                    id: id.into(),
                    kind: DraftProposalKind::ChatReply,
                    context_id: ContextKind::Work,
                    account_id: AccountId("acc-1".into()),
                    conversation_id: Some("conv-1".into()),
                    body: body.into(),
                    event_id: None,
                    title: None,
                    start_epoch_secs: None,
                    end_epoch_secs: None,
                    description: None,
                    location: None,
                },
            )
            .expect("seed draft");
        }
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.apply_screen_state(Some("drafts-preview"));
        assert_eq!(
            (
                hub.section(),
                hub.selected_draft_preview().expect("preview")
            ),
            (HubSection::Drafts, Some("Antwort an Anna".to_string()))
        );
    }

    #[test]
    fn screen_state_settings_devices_opens_settings_on_geraete() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("settings-devices"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Devices)
        );
    }

    #[test]
    fn screen_state_settings_accounts_opens_settings_on_accounts() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("settings-accounts"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Accounts)
        );
    }

    #[test]
    fn screen_state_settings_notifications_opens_settings_on_notifications() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("settings-notifications"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Notifications)
        );
    }

    #[test]
    fn screen_state_settings_startup_opens_settings_on_startup() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("settings-startup"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Startup)
        );
    }

    #[test]
    fn screen_state_settings_sync_opens_settings_on_sync() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("settings-sync"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Sync)
        );
    }

    #[test]
    fn screen_state_settings_news_feeds_opens_settings_on_news_feeds() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("settings-news-feeds"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::NewsFeeds)
        );
    }

    #[test]
    fn screen_state_settings_hub_opens_settings_on_hub() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("settings-hub"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Hub)
        );
    }

    #[test]
    fn screen_state_settings_babelfish_opens_settings_on_babelfish() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("settings-babelfish"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Babelfish)
        );
    }

    #[test]
    fn screen_state_settings_transcription_opens_settings_on_transcription() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("settings-transcription"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Transcription)
        );
    }

    #[test]
    fn screen_state_settings_hub_backup_opens_settings_on_hub_backup() {
        let mut hub = fresh_hub();
        hub.apply_screen_state(Some("settings-hub-backup"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::HubBackup)
        );
    }

    fn hub_with_address_books(enabled: bool) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            address_book_sources: vec![AddressBookSourceConfig {
                id: "book-work".into(),
                account_id: AccountId("work".into()),
                kind: xbabel_core::AddressBookSourceKind::CardDav,
                context: ContextKind::Work,
                name: "Kontakte Arbeit".into(),
                enabled,
                url: String::new(),
                username: None,
            }],
            ..HubConfig::default()
        };
        HubController::boot(config, Box::new(store)).expect("boot")
    }

    #[test]
    fn screen_state_personen_form_opens_the_new_person_form() {
        let mut hub = hub_with_address_books(true);
        hub.apply_screen_state(Some("personen-form"));
        assert_eq!(
            (hub.section(), hub.personen_new_entry_open()),
            (HubSection::Personen, true)
        );
        assert!(matches!(
            hub.personen_new_entry(),
            PersonenNewEntry::Form(_)
        ));
    }

    #[test]
    fn screen_state_personen_hint_opens_the_address_book_hint() {
        let mut hub = hub_with_address_books(false);
        hub.apply_screen_state(Some("personen-hint"));
        assert_eq!(
            (hub.section(), hub.personen_new_entry_open()),
            (HubSection::Personen, true)
        );
        assert!(matches!(
            hub.personen_new_entry(),
            PersonenNewEntry::Hint(_)
        ));
    }
}
