//! Named screen states for the screenshot run: `XBABEL_SCREEN=<name>` opens one at startup.

use super::*;

/// One named screen state of the screenshot run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenState {
    CalendarDay,
    CalendarMonth,
    CalendarAgenda,
    NewChat,
    PersonenForm,
    PersonenHint,
    DraftsPreview,
    /// The command palette open with the query «Anna» and its hits.
    Palette,
    Settings(SettingsArea),
    /// Dev fixtures only: Chats with the fixture Direct **Conversation** open.
    #[cfg(feature = "screenshot-fixtures")]
    ChatOpen,
    /// Dev fixtures only: a connected 1:1 **Call** with the fixture **Call** **Provider**.
    #[cfg(feature = "screenshot-fixtures")]
    CallCockpit,
    /// Dev fixtures only: a connected **Call** with the synthetic picture load of
    /// `frame-budget.sh --call`.
    #[cfg(feature = "screenshot-fixtures")]
    CallLoad,
    /// Dev fixtures only: the Calendar Week view on a pinned calendar clock.
    #[cfg(feature = "screenshot-fixtures")]
    CalendarWeek,
}

/// Every screen state with its `XBABEL_SCREEN` name.
const SCREEN_STATE_NAMES: [(ScreenState, &str); 18] = [
    (ScreenState::CalendarDay, "calendar-day"),
    (ScreenState::CalendarMonth, "calendar-month"),
    (ScreenState::CalendarAgenda, "calendar-agenda"),
    (ScreenState::NewChat, "new-chat"),
    (ScreenState::PersonenForm, "personen-form"),
    (ScreenState::PersonenHint, "personen-hint"),
    (ScreenState::DraftsPreview, "drafts-preview"),
    (ScreenState::Palette, "palette"),
    (
        ScreenState::Settings(SettingsArea::Devices),
        "settings-devices",
    ),
    (
        ScreenState::Settings(SettingsArea::Accounts),
        "settings-accounts",
    ),
    (
        ScreenState::Settings(SettingsArea::Notifications),
        "settings-notifications",
    ),
    (
        ScreenState::Settings(SettingsArea::Startup),
        "settings-startup",
    ),
    (ScreenState::Settings(SettingsArea::Sync), "settings-sync"),
    (
        ScreenState::Settings(SettingsArea::NewsFeeds),
        "settings-news-feeds",
    ),
    (ScreenState::Settings(SettingsArea::Hub), "settings-hub"),
    (
        ScreenState::Settings(SettingsArea::Babelfish),
        "settings-babelfish",
    ),
    (
        ScreenState::Settings(SettingsArea::Transcription),
        "settings-transcription",
    ),
    (
        ScreenState::Settings(SettingsArea::HubBackup),
        "settings-hub-backup",
    ),
];

/// Every name this build knows: the dev fixtures add theirs only in a build with them.
fn known_screen_states() -> impl Iterator<Item = &'static (ScreenState, &'static str)> {
    #[cfg(feature = "screenshot-fixtures")]
    let fixtures = super::screenshot_fixture::FIXTURE_SCREEN_STATE_NAMES.iter();
    #[cfg(not(feature = "screenshot-fixtures"))]
    let fixtures = std::iter::empty();
    SCREEN_STATE_NAMES.iter().chain(fixtures)
}

impl ScreenState {
    /// The `XBABEL_SCREEN` name of this state. Only the round-trip test asks for it.
    #[cfg(test)]
    pub fn name(self) -> &'static str {
        known_screen_states()
            .find(|(state, _)| *state == self)
            .map_or("", |(_, name)| name)
    }
}

impl std::str::FromStr for ScreenState {
    type Err = String;

    /// An unknown name is an error that carries the name.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        known_screen_states()
            .find(|(_, known)| *known == name)
            .map(|(state, _)| *state)
            .ok_or_else(|| name.to_string())
    }
}

impl HubController {
    /// The `XBABEL_SCREEN` value from the Hub start: a known name opens its state, an
    /// unknown name is logged once and ignored, no value opens nothing.
    pub fn apply_named_screen_state(&mut self, name: Option<&str>) {
        match name.map(str::parse::<ScreenState>) {
            Some(Ok(state)) => self.apply_screen_state(state),
            Some(Err(unknown)) => eprintln!("xbabel-screen-state unknown {unknown}; ignored"),
            None => {}
        }
    }

    /// Puts the **Hub** into the screen state through the methods a click uses,
    /// minus their saves: the rail part uses `show_section`, which writes no launch
    /// section, and a section the **Hub** opens on its own (a connected **Call**) is not
    /// saved either. No other step of a screen state reaches the config, store or keyring.
    pub fn apply_screen_state(&mut self, state: ScreenState) {
        self.screen_state_applying = true;
        self.open_screen_state(state);
        self.screen_state_applying = false;
    }

    fn open_screen_state(&mut self, state: ScreenState) {
        match state {
            ScreenState::CalendarDay => self.open_calendar_view(CalendarView::Day),
            ScreenState::CalendarMonth => self.open_calendar_view(CalendarView::Month),
            ScreenState::CalendarAgenda => self.open_calendar_view(CalendarView::Agenda),
            ScreenState::NewChat => {
                self.show_section(HubSection::Chats);
                self.begin_neuer_chat();
            }
            // Form or hint is the Hub's own choice: the hint shows while no address book is on.
            ScreenState::PersonenForm | ScreenState::PersonenHint => self.open_personen_new_entry(),
            ScreenState::DraftsPreview => self.open_first_draft(),
            ScreenState::Palette => self.hold_pending_palette_query("Anna"),
            ScreenState::Settings(area) => self.open_settings_area(area),
            #[cfg(feature = "screenshot-fixtures")]
            ScreenState::ChatOpen => self.open_fixture_chat(),
            #[cfg(feature = "screenshot-fixtures")]
            ScreenState::CallCockpit => self.open_fixture_call(),
            #[cfg(feature = "screenshot-fixtures")]
            ScreenState::CallLoad => self.open_fixture_call_load(),
            #[cfg(feature = "screenshot-fixtures")]
            ScreenState::CalendarWeek => {
                self.calendar_clock_pin = chrono::NaiveTime::from_hms_opt(12, 0, 0);
                self.open_calendar_view(CalendarView::Week);
            }
        }
    }

    /// The calendar views' «now» from the UI's one wall-clock `reading`: the reading itself,
    /// or, after the dev fixtures' `calendar-week`, the pinned time of day on the reading's
    /// Hub-local day. The controller never reads the wall clock itself.
    pub fn calendar_clock(
        &self,
        reading: chrono::DateTime<chrono::Utc>,
    ) -> chrono::DateTime<chrono::Utc> {
        #[cfg(feature = "screenshot-fixtures")]
        if let Some(pin) = self.calendar_clock_pin {
            let zone: chrono_tz::Tz = self.hub_time_zone().parse().unwrap_or(chrono_tz::UTC);
            let day = reading.with_timezone(&zone).date_naive();
            if let Some(pinned) = day.and_time(pin).and_local_timezone(zone).earliest() {
                return pinned.with_timezone(&chrono::Utc);
            }
        }
        reading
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
pub(super) mod tests {
    use super::*;
    use xbabel_core::{AddressBookSourceConfig, DraftProposal, DraftProposalKind};
    use xbabel_store::SqliteHubStore;

    fn fresh_hub() -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        HubController::boot(HubConfig::default(), Box::new(store)).expect("boot")
    }

    #[test]
    fn every_documented_screen_state_name_round_trips_and_an_unknown_name_is_an_error() {
        let documented = [
            "calendar-day",
            "calendar-month",
            "calendar-agenda",
            "new-chat",
            "personen-form",
            "personen-hint",
            "drafts-preview",
            "palette",
            "settings-devices",
            "settings-accounts",
            "settings-notifications",
            "settings-startup",
            "settings-sync",
            "settings-news-feeds",
            "settings-hub",
            "settings-babelfish",
            "settings-transcription",
            "settings-hub-backup",
        ];
        for name in documented {
            let state: ScreenState = name.parse().expect(name);
            assert_eq!(state.name(), name);
        }
        assert!("no-such-screen".parse::<ScreenState>().is_err());
    }

    #[test]
    fn screen_state_calendar_day_opens_the_calendar_day_view() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("calendar-day"));
        assert_eq!(
            (hub.section(), hub.calendar_view()),
            (HubSection::Calendar, CalendarView::Day)
        );
    }

    /// Boots on a stored config file and a store file, runs `before` (the shell start,
    /// e.g. attaching the dev fixtures), applies `name`, then reads both files again.
    pub(in crate::controller) fn assert_screen_state_writes_nothing(
        config: HubConfig,
        name: &str,
        before: impl FnOnce(&mut HubController),
    ) {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let db = dir.path().join("hub.db");
        xbabel_store::save_config(&path, &config).expect("store config");
        let stored = std::fs::read_to_string(&path).expect("read stored configuration");
        let store = SqliteHubStore::open(&db).expect("store");
        let mut hub = HubController::boot_with_secrets(
            config.clone(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        before(&mut hub);
        hub.apply_named_screen_state(Some(name));
        assert_eq!(
            std::fs::read_to_string(&path).expect("read configuration again"),
            stored
        );
        assert_eq!(hub.config(), &config);
        let reread = SqliteHubStore::open(&db).expect("store again");
        assert_eq!(
            xbabel_store::HubStore::list_conversations(&reread).expect("conversations"),
            Vec::new()
        );
    }

    #[test]
    fn applying_a_screen_state_writes_nothing_to_the_config() {
        assert_screen_state_writes_nothing(HubConfig::default(), "calendar-day", |_| {});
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
        hub.apply_named_screen_state(Some("no-such-screen"));
        assert_eq!(hub.section(), HubSection::Calls);
    }

    #[cfg(not(feature = "screenshot-fixtures"))]
    #[test]
    fn chat_open_is_an_unknown_screen_state_without_the_dev_fixtures() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            launch_section: xbabel_core::HubLaunchSection::Calls,
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example Corp".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert!("chat-open".parse::<ScreenState>().is_err());
        hub.apply_named_screen_state(Some("chat-open"));
        assert_eq!(hub.section(), HubSection::Calls);
    }

    #[cfg(not(feature = "screenshot-fixtures"))]
    #[test]
    fn call_cockpit_is_an_unknown_screen_state_without_the_dev_fixtures() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            launch_section: xbabel_core::HubLaunchSection::Today,
            accounts: vec![AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example Corp".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert!("call-cockpit".parse::<ScreenState>().is_err());
        hub.apply_named_screen_state(Some("call-cockpit"));
        assert_eq!(
            (hub.section(), hub.call_banner().is_none()),
            (HubSection::Today, true)
        );
    }

    #[cfg(not(feature = "screenshot-fixtures"))]
    #[test]
    fn calendar_week_keeps_the_wall_clock_without_the_dev_fixtures() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("calendar-week"));
        let reading = chrono::DateTime::from_timestamp(1_765_350_600, 0).expect("reading");
        assert_eq!(hub.calendar_clock(reading).timestamp(), 1_765_350_600);
    }

    #[test]
    fn screen_state_palette_leaves_the_pending_palette_query_anna() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("palette"));
        assert_eq!(hub.take_pending_palette_query().as_deref(), Some("Anna"));
    }

    #[test]
    fn the_pending_palette_query_is_gone_after_one_take() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("palette"));
        let _ = hub.take_pending_palette_query();
        assert_eq!(hub.take_pending_palette_query(), None);
    }

    #[test]
    fn the_palette_search_for_the_pending_query_finds_anna_as_a_person() {
        let mut hub = fresh_hub();
        hub.person_mail_index_mut()
            .ingest_address_book(vec![xbabel_core::AddressBookEntry {
                source_id: "work-book".into(),
                display_name: "Anna Example".into(),
                emails: vec!["anna@example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
                image: None,
            }]);
        hub.apply_named_screen_state(Some("palette"));
        let query = hub.take_pending_palette_query().expect("pending query");
        let people: Vec<String> = hub
            .search_palette(&query)
            .expect("palette")
            .into_iter()
            .filter_map(|item| match item {
                PaletteItem::Person { title, .. } => Some(title),
                _ => None,
            })
            .collect();
        assert_eq!(people, vec!["Anna Example".to_string()]);
    }

    #[test]
    fn applying_the_palette_screen_state_writes_nothing() {
        assert_screen_state_writes_nothing(HubConfig::default(), "palette", |_| {});
    }

    #[test]
    fn screen_state_calendar_month_opens_the_calendar_month_view() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("calendar-month"));
        assert_eq!(
            (hub.section(), hub.calendar_view()),
            (HubSection::Calendar, CalendarView::Month)
        );
    }

    #[test]
    fn screen_state_calendar_agenda_opens_the_calendar_agenda_view() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("calendar-agenda"));
        assert_eq!(
            (hub.section(), hub.calendar_view()),
            (HubSection::Calendar, CalendarView::Agenda)
        );
    }

    #[test]
    fn screen_state_new_chat_opens_the_new_chat_card_on_chats() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("new-chat"));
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
        hub.apply_named_screen_state(Some("drafts-preview"));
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
        hub.apply_named_screen_state(Some("settings-devices"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Devices)
        );
    }

    #[test]
    fn screen_state_settings_accounts_opens_settings_on_accounts() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("settings-accounts"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Accounts)
        );
    }

    #[test]
    fn screen_state_settings_notifications_opens_settings_on_notifications() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("settings-notifications"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Notifications)
        );
    }

    #[test]
    fn screen_state_settings_startup_opens_settings_on_startup() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("settings-startup"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Startup)
        );
    }

    #[test]
    fn screen_state_settings_sync_opens_settings_on_sync() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("settings-sync"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Sync)
        );
    }

    #[test]
    fn screen_state_settings_news_feeds_opens_settings_on_news_feeds() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("settings-news-feeds"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::NewsFeeds)
        );
    }

    #[test]
    fn screen_state_settings_hub_opens_settings_on_hub() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("settings-hub"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Hub)
        );
    }

    #[test]
    fn screen_state_settings_babelfish_opens_settings_on_babelfish() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("settings-babelfish"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Babelfish)
        );
    }

    #[test]
    fn screen_state_settings_transcription_opens_settings_on_transcription() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("settings-transcription"));
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Transcription)
        );
    }

    #[test]
    fn screen_state_settings_hub_backup_opens_settings_on_hub_backup() {
        let mut hub = fresh_hub();
        hub.apply_named_screen_state(Some("settings-hub-backup"));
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
        hub.apply_named_screen_state(Some("personen-form"));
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
        hub.apply_named_screen_state(Some("personen-hint"));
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
