pub(crate) use chrono::{
    DateTime, Datelike, Duration, Local, Months, NaiveDate, TimeZone, Utc, Weekday,
};
pub(crate) use std::collections::{HashMap, HashSet};
pub(crate) use std::path::PathBuf;
pub(crate) use xbabel_calendar::caldav::{CalDavEventWrite, DiscoveredCalendar};
pub(crate) use xbabel_calendar::google::{
    GoogleCalendarInfo, GoogleEventWrite, GoogleOAuthSecret, google_calendar_source_url,
    google_secret_key,
};
pub(crate) use xbabel_calendar::ics::split_series_occurrence;
pub(crate) use xbabel_calendar::layout::{
    SimpleRepeat, conflicting_events, generate_jitsi_room_url,
};
pub(crate) use xbabel_calendar::outlook::{
    OUTLOOK_GRAPH_API_BASE, OutlookEventWrite, outlook_calendar_source_url,
};
pub(crate) use xbabel_calendar::sync::{
    SYNC_INTERVAL_SECS, SourceSyncError, SyncReport, caldav_secret_key, rsvp_on_source,
    sync_calendar_sources, write_event_to_source, write_google_event_to_source,
    write_outlook_event_to_source,
};
pub(crate) use xbabel_core::{
    AccountId, CalendarSourceKind, ContextFilter, ContextKind, ConversationSummary, MeetingLink,
    MeetingPlatform, ProviderError, ProviderKind, RsvpStatus, UnifiedEvent,
    detect_meeting_platform,
};
pub(crate) use xbabel_stage::MeetingStageController;
pub(crate) use xbabel_stage::chromium::stage_partition_name;
pub(crate) use xbabel_stage::reminders::{DueReminder, QuietHoursWindow, ReminderScheduler};
pub(crate) use xbabel_store::{
    AccountConfig, CalendarSourceConfig, HubConfig, HubStore, HubStoreEventCache,
    InMemorySecretStore, SecretStore, StoreError, save_config,
};
pub(crate) use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeetingLinkChoice {
    None,
    Jitsi,
    GoogleMeet,
    TeamsMeeting,
    Custom(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventDraft {
    pub title: String,
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    pub location: Option<String>,
    pub description: Option<String>,
    pub repeat: SimpleRepeat,
    pub meeting_link: MeetingLinkChoice,
    pub extra_target_source_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubSection {
    Calendar,
    Chats,
    Calls,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarView {
    Day,
    Week,
    Month,
    Agenda,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickCommand {
    NewEvent,
    JoinNextMeeting,
    SwitchContext(ContextFilter),
    SyncNow,
    JumpToday,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaletteItem {
    Command {
        id: &'static str,
        label: &'static str,
        hint: &'static str,
        action: QuickCommand,
    },
    Event {
        event_id: String,
        title: String,
        subtitle: String,
        has_meeting_link: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaletteOutcome {
    OpenNewEventEditor,
    JoinedMeeting(String),
    SwitchedContext(ContextFilter),
    TriggerSync,
    JumpedToEvent(String),
    JumpedToday,
    NoNextMeeting,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveStageInfo {
    pub event_id: String,
    pub title: String,
    pub account_id: AccountId,
    pub context: ContextKind,
    pub link: MeetingLink,
    pub started_epoch_secs: i64,
    pub muted: bool,
}

#[derive(Default)]
struct NoopStageController;

impl MeetingStageController for NoopStageController {
    fn open_stage(
        &mut self,
        _account_id: &AccountId,
        _link: &MeetingLink,
    ) -> Result<(), ProviderError> {
        Ok(())
    }

    fn toggle_mute(&mut self) -> Result<String, ProviderError> {
        Ok(String::from("noop"))
    }

    fn close_stage(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
}

pub struct HubController {
    config: HubConfig,
    config_path: Option<PathBuf>,
    store: Box<dyn HubStore>,
    secrets: Box<dyn SecretStore>,
    stage: Box<dyn MeetingStageController>,
    active_stage: Option<ActiveStageInfo>,
    reminders: ReminderScheduler,
    pending_reminders: Vec<DueReminder>,
    section: HubSection,
    context_filter: ContextFilter,
    calendar_view: CalendarView,
    anchor_date: NaiveDate,
    cached_events: Vec<UnifiedEvent>,
    cached_conversations: Vec<ConversationSummary>,
    selected_event_id: Option<String>,
    last_sync_epoch_secs: Option<i64>,
    last_sync_errors: Vec<SourceSyncError>,
}

mod calendar;
mod chats;
mod palette;
mod settings;
mod stage;

impl HubController {
    #[allow(dead_code)]
    pub fn boot(config: HubConfig, store: Box<dyn HubStore>) -> Result<Self, StoreError> {
        Self::boot_with_secrets(
            config,
            None,
            store,
            Box::new(InMemorySecretStore::default()),
        )
    }
    #[allow(dead_code)]
    pub fn boot_with_secrets(
        config: HubConfig,
        config_path: Option<PathBuf>,
        store: Box<dyn HubStore>,
        secrets: Box<dyn SecretStore>,
    ) -> Result<Self, StoreError> {
        Self::boot_with_stage(
            config,
            config_path,
            store,
            secrets,
            Box::new(NoopStageController),
        )
    }
    pub fn boot_with_stage(
        config: HubConfig,
        config_path: Option<PathBuf>,
        store: Box<dyn HubStore>,
        secrets: Box<dyn SecretStore>,
        stage: Box<dyn MeetingStageController>,
    ) -> Result<Self, StoreError> {
        let cached_events = store.list_events_in_range(i64::MIN / 2, i64::MAX / 2)?;
        let cached_conversations = store.list_conversations()?;
        Ok(Self {
            config,
            config_path,
            store,
            secrets,
            stage,
            active_stage: None,
            reminders: ReminderScheduler::default(),
            pending_reminders: Vec::new(),
            section: HubSection::Calendar,
            context_filter: ContextFilter::All,
            calendar_view: CalendarView::Week,
            anchor_date: Local::now().date_naive(),
            cached_events,
            cached_conversations,
            selected_event_id: None,
            last_sync_epoch_secs: None,
            last_sync_errors: Vec::new(),
        })
    }
    pub fn config(&self) -> &HubConfig {
        &self.config
    }
    pub fn secrets(&self) -> &dyn SecretStore {
        &*self.secrets
    }
    pub fn secrets_mut(&mut self) -> &mut dyn SecretStore {
        &mut *self.secrets
    }
    pub fn section(&self) -> HubSection {
        self.section
    }
    pub fn set_section(&mut self, section: HubSection) {
        self.section = section;
    }
    pub fn context_filter(&self) -> ContextFilter {
        self.context_filter
    }
    pub fn set_context_filter(&mut self, filter: ContextFilter) {
        self.context_filter = filter;
        let still_visible = self
            .selected_event_id
            .as_deref()
            .is_some_and(|id| self.visible_events().iter().any(|ev| ev.id == id));
        if !still_visible {
            self.selected_event_id = None;
        }
    }
    fn refresh_from_store(&mut self) -> Result<(), StoreError> {
        self.cached_events = self
            .store
            .list_events_in_range(i64::MIN / 2, i64::MAX / 2)?;
        Ok(())
    }
    fn persist_config(&self) -> Result<(), StoreError> {
        if let Some(path) = &self.config_path {
            save_config(path, &self.config)?;
        }
        Ok(())
    }
}

fn event_to_palette_item(ev: &UnifiedEvent) -> PaletteItem {
    PaletteItem::Event {
        event_id: ev.id.clone(),
        title: ev.title.clone(),
        subtitle: format_palette_subtitle(ev),
        has_meeting_link: !ev.meeting_links.is_empty(),
    }
}

fn event_local_date(ev: &UnifiedEvent) -> Option<NaiveDate> {
    if let Some(day_str) = &ev.all_day_date
        && let Ok(date) = NaiveDate::parse_from_str(day_str, "%Y-%m-%d")
    {
        return Some(date);
    }
    DateTime::from_timestamp(ev.start_epoch_secs, 0).map(|dt| dt.with_timezone(&Local).date_naive())
}

fn format_palette_subtitle(ev: &UnifiedEvent) -> String {
    if let Some(day) = &ev.all_day_date {
        return format!("Ganztägig ({day})");
    }
    let start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
        .map(|dt| {
            dt.with_timezone(&Local)
                .format("%d.%m.%Y %H:%M")
                .to_string()
        })
        .unwrap_or_else(|| ev.start_epoch_secs.to_string());
    let end = DateTime::from_timestamp(ev.end_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_else(|| ev.end_epoch_secs.to_string());
    format!("{start}–{end}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::{
        AccountId, CalendarSourceKind, ContextFilter, ContextKind, ProviderKind, UnifiedEvent,
    };
    use xbabel_store::{AccountConfig, CalendarSourceConfig, HubConfig, HubStore, SqliteHubStore};

    #[test]
    fn boots_from_cache_filters_by_context_and_clears_hidden_selection() {
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work-teams".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("pers-icloud".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Personal,
                },
            ],
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-1".into(),
                account_id: AccountId("work-teams".into()),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Work".into(),
                color_hex: "#F5C542".into(),
                enabled: true,
                writable: true,
                url: String::new(),
                username: None,
            }],
            ..HubConfig::default()
        };

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let work_ev = UnifiedEvent {
            id: "ev-work".into(),
            ical_uid: None,
            title: "Sprint Planning".into(),
            start_epoch_secs: 100,
            end_epoch_secs: 200,
            source_accounts: vec![AccountId("work-teams".into())],
            meeting_links: vec![],
            ..UnifiedEvent::default()
        };
        let personal_ev = UnifiedEvent {
            id: "ev-pers".into(),
            ical_uid: None,
            title: "Family Dinner".into(),
            start_epoch_secs: 300,
            end_epoch_secs: 400,
            source_accounts: vec![AccountId("pers-icloud".into())],
            meeting_links: vec![],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&work_ev).expect("upsert work");
        store
            .upsert_unified_event(&personal_ev)
            .expect("upsert personal");

        let mut hub = HubController::boot(config, Box::new(store)).expect("boot hub");
        assert_eq!(hub.section(), HubSection::Calendar);
        assert_eq!(hub.context_filter(), ContextFilter::All);
        assert_eq!(hub.calendar_view(), CalendarView::Week);
        assert_eq!(hub.visible_events().len(), 2);

        hub.select_event("ev-pers");
        assert_eq!(hub.selected_event().map(|e| e.id.as_str()), Some("ev-pers"));

        hub.set_context_filter(ContextFilter::Work);
        let visible = hub.visible_events();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].id, "ev-work");
        assert_eq!(hub.selected_event(), None);

        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(hub.visible_events().len(), 1);
        assert_eq!(hub.visible_events()[0].id, "ev-pers");

        hub.set_section(HubSection::Chats);
        hub.set_calendar_view(CalendarView::Agenda);
        assert_eq!(hub.section(), HubSection::Chats);
        assert_eq!(hub.calendar_view(), CalendarView::Agenda);
    }

    #[test]
    fn boots_cached_conversations_filters_by_context_and_keeps_palette_on_events() {
        use xbabel_core::{ConversationKind, ConversationSummary};

        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work-teams".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("pers-teams".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("hub.sqlite");
        {
            let mut store = SqliteHubStore::open(&path).expect("open store");
            store
                .upsert_conversation(&ConversationSummary {
                    id: "chat-ada".into(),
                    account_id: AccountId("work-teams".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada Lovelace".into(),
                    unread_count: 2,
                    latest_line: "Ship the hub".into(),
                })
                .expect("upsert direct");
            store
                .upsert_conversation(&ConversationSummary {
                    id: "chat-family".into(),
                    account_id: AccountId("pers-teams".into()),
                    context: ContextKind::Personal,
                    kind: ConversationKind::Group,
                    title: "Family".into(),
                    unread_count: 0,
                    latest_line: "Dinner?".into(),
                })
                .expect("upsert group");
            store
                .upsert_conversation(&ConversationSummary {
                    id: "chat-bot".into(),
                    account_id: AccountId("work-teams".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Bot,
                    title: "Deploy bot".into(),
                    unread_count: 1,
                    latest_line: "Build finished".into(),
                })
                .expect("upsert bot");
            let channel = store.upsert_conversation(&ConversationSummary {
                id: "chan-general".into(),
                account_id: AccountId("work-teams".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Channel,
                title: "General".into(),
                unread_count: 4,
                latest_line: "stand-up".into(),
            });
            assert!(channel.is_err(), "channels are not stored");
            let meeting = store.upsert_conversation(&ConversationSummary {
                id: "meet-chat".into(),
                account_id: AccountId("work-teams".into()),
                context: ContextKind::Work,
                kind: ConversationKind::MeetingChat,
                title: "Sprint meeting".into(),
                unread_count: 1,
                latest_line: "notes".into(),
            });
            assert!(meeting.is_err(), "meeting chats are not stored");
        }

        let store = SqliteHubStore::open(&path).expect("reopen store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot hub");
        assert_eq!(
            hub.account_display_name(&AccountId("work-teams".into())),
            "Work"
        );
        let all = hub.visible_conversations();
        assert_eq!(
            all.iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ada Lovelace", "Deploy bot", "Family"]
        );
        assert_eq!(all[0].unread_count, 2);
        assert_eq!(all[0].latest_line, "Ship the hub");
        assert_eq!(all[0].kind, ConversationKind::Direct);

        hub.set_context_filter(ContextFilter::Work);
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ada Lovelace", "Deploy bot"]
        );
        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Family"]
        );

        for query in ["Ada Lovelace", "Ship the hub"] {
            let hits = hub.search_palette(query).expect("palette");
            assert!(
                hits.iter()
                    .all(|item| matches!(item, PaletteItem::Command { .. })),
                "palette stays on events and commands for {query}"
            );
        }
    }

    #[test]
    fn adds_ics_and_caldav_sources_storing_password_only_in_secret_store() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use xbabel_calendar::caldav::DiscoveredCalendar;
        use xbabel_store::{InMemorySecretStore, load_config};

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock ics");
        let addr = listener.local_addr().expect("addr");
        let handle = std::thread::spawn(move || {
            if let Ok((mut s, _)) = listener.accept() {
                let mut buf = [0u8; 1024];
                let _ = s.read(&mut buf);
                let body = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:ics-1@xbabel\r\nSUMMARY:Synced Holiday\r\nDTSTART:20261201T120000Z\r\nDTEND:20261201T130000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = s.write_all(resp.as_bytes());
            }
        });

        let dir = tempfile::tempdir().expect("tempdir");
        let cfg_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let secrets = InMemorySecretStore::default();

        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(cfg_path.clone()),
            Box::new(store),
            Box::new(secrets),
        )
        .expect("boot");

        let ics_id = hub
            .add_ics_source(
                "Holidays",
                &format!("http://{addr}/holidays.ics"),
                ContextKind::Personal,
                "#2DD4BF",
            )
            .expect("add ics");

        hub.add_caldav_sources(
            "iCloud",
            "joe@icloud.example.com",
            "super-secret-app-pw",
            ContextKind::Personal,
            vec![DiscoveredCalendar {
                name: "Family".into(),
                url: "https://caldav.icloud.com/123/calendars/family/".into(),
                color_hex: "#F5C542".into(),
                writable: true,
            }],
        )
        .expect("add caldav");

        let saved_toml = std::fs::read_to_string(&cfg_path).expect("read config.toml");
        assert!(!saved_toml.contains("super-secret-app-pw"));
        let reloaded = load_config(&cfg_path).expect("reload");
        assert_eq!(reloaded.calendar_sources.len(), 2);

        hub.toggle_calendar_source(&ics_id, false)
            .expect("disable ics");
        assert!(!hub.config().calendar_sources[0].enabled);
        hub.toggle_calendar_source(&ics_id, true)
            .expect("enable ics");
        hub.set_source_color(&ics_id, "#FB923C").expect("set color");
        assert_eq!(hub.config().calendar_sources[0].color_hex, "#FB923C");

        // Disable CalDAV source so sync_now only fetches our local mock ICS server.
        let caldav_id = hub.config().calendar_sources[1].id.clone();
        hub.toggle_calendar_source(&caldav_id, false)
            .expect("disable caldav");

        let now = chrono::Utc::now().timestamp();
        let report = hub.sync_now(now).expect("sync_now");
        handle.join().expect("mock join");
        assert_eq!(report.synced_sources, 1);
        assert!(
            hub.visible_events()
                .iter()
                .any(|e| e.title == "Synced Holiday")
        );

        // Toggling the source off hides its events immediately.
        hub.toggle_calendar_source(&ics_id, false)
            .expect("disable ics");
        assert!(hub.visible_events().is_empty());
    }

    #[test]
    fn surfaces_sync_error_without_dropping_cached_events() {
        use xbabel_store::InMemorySecretStore;

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "cached-1".into(),
                title: "Cached Meeting".into(),
                start_epoch_secs: 1_700_000_000,
                end_epoch_secs: 1_700_003_600,
                source_accounts: vec![AccountId("acc-1".into())],
                source_ids: vec!["src-1".into()],
                ..UnifiedEvent::default()
            })
            .expect("seed cached event");

        let mut hub = HubController::boot_with_secrets(
            HubConfig {
                calendar_sources: vec![CalendarSourceConfig {
                    id: "src-1".into(),
                    account_id: AccountId("acc-1".into()),
                    kind: CalendarSourceKind::IcsFeed,
                    context: ContextKind::Work,
                    name: "Unreachable ICS".into(),
                    color_hex: "#EF4444".into(),
                    enabled: true,
                    writable: false,
                    url: "http://127.0.0.1:9/dead.ics".into(),
                    username: None,
                }],
                ..HubConfig::default()
            },
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let report = hub.sync_now(1_700_000_000).expect("sync returns report");
        assert_eq!(report.errors.len(), 1);
        assert_eq!(hub.last_sync_errors().len(), 1);
        assert_eq!(hub.visible_events().len(), 1);
        assert_eq!(hub.visible_events()[0].title, "Cached Meeting");
    }

    #[test]
    fn navigates_anchor_date_and_filters_events_per_view() {
        use chrono::{NaiveDate, TimeZone, Utc};

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let day1 = Utc
            .with_ymd_and_hms(2026, 12, 1, 9, 0, 0)
            .unwrap()
            .timestamp();
        let day5 = Utc
            .with_ymd_and_hms(2026, 12, 5, 11, 0, 0)
            .unwrap()
            .timestamp();
        let next_month = Utc
            .with_ymd_and_hms(2027, 1, 10, 14, 0, 0)
            .unwrap()
            .timestamp();

        for (id, title, start) in [
            ("d1", "Day 1", day1),
            ("d5", "Day 5", day5),
            ("m2", "Next Month", next_month),
        ] {
            store
                .upsert_unified_event(&UnifiedEvent {
                    id: id.into(),
                    title: title.into(),
                    start_epoch_secs: start,
                    end_epoch_secs: start + 3600,
                    ..UnifiedEvent::default()
                })
                .expect("seed");
        }

        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());

        hub.set_calendar_view(CalendarView::Day);
        assert_eq!(hub.events_for_active_view().len(), 1);
        assert_eq!(hub.events_for_active_view()[0].id, "d1");

        hub.set_calendar_view(CalendarView::Week);
        assert_eq!(hub.events_for_active_view().len(), 2);

        hub.set_calendar_view(CalendarView::Month);
        assert_eq!(hub.events_for_active_view().len(), 2);

        hub.step_period(1);
        assert_eq!(
            hub.anchor_date(),
            NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()
        );
        assert_eq!(hub.events_for_active_view().len(), 1);
        assert_eq!(hub.events_for_active_view()[0].id, "m2");

        hub.set_calendar_view(CalendarView::Agenda);
        hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());
        assert_eq!(hub.events_for_active_view().len(), 3);
    }

    #[test]
    fn creates_event_in_context_default_calendar_with_jitsi_link_and_extra_targets() {
        use chrono::{NaiveDate, TimeZone, Utc};
        use xbabel_calendar::layout::SimpleRepeat;
        use xbabel_core::MeetingPlatform;

        let config = HubConfig {
            work_default_calendar_id: Some("src-work".into()),
            accounts: vec![
                AccountConfig {
                    id: AccountId("acc-work".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("acc-work-2".into()),
                    display_name: "Work 2".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("acc-ics".into()),
                    display_name: "Work ICS".into(),
                    provider: ProviderKind::ExternalPlugin("ics".into()),
                    context: ContextKind::Work,
                },
            ],
            calendar_sources: vec![
                CalendarSourceConfig {
                    id: "src-work".into(),
                    account_id: AccountId("acc-work".into()),
                    kind: CalendarSourceKind::CalDav,
                    context: ContextKind::Work,
                    name: "Work Main".into(),
                    color_hex: "#F5C542".into(),
                    enabled: true,
                    writable: true,
                    url: String::new(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "src-work-2".into(),
                    account_id: AccountId("acc-work-2".into()),
                    kind: CalendarSourceKind::CalDav,
                    context: ContextKind::Work,
                    name: "Work Team".into(),
                    color_hex: "#2DD4BF".into(),
                    enabled: true,
                    writable: true,
                    url: String::new(),
                    username: None,
                },
                CalendarSourceConfig {
                    id: "src-ics".into(),
                    account_id: AccountId("acc-ics".into()),
                    kind: CalendarSourceKind::IcsFeed,
                    context: ContextKind::Work,
                    name: "Read Only ICS".into(),
                    color_hex: "#94A3B8".into(),
                    enabled: true,
                    writable: false,
                    url: String::new(),
                    username: None,
                },
            ],
            ..HubConfig::default()
        };

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-ro".into(),
                title: "Holiday ICS".into(),
                start_epoch_secs: 100,
                end_epoch_secs: 200,
                read_only: true,
                source_ids: vec!["src-ics".into()],
                source_accounts: vec![AccountId("acc-ics".into())],
                ..UnifiedEvent::default()
            })
            .expect("seed read-only");

        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);

        let start = Utc
            .with_ymd_and_hms(2026, 12, 2, 10, 0, 0)
            .unwrap()
            .timestamp();
        let created = hub
            .create_event(EventDraft {
                title: "Design Review".into(),
                start_epoch_secs: start,
                end_epoch_secs: start + 3600,
                location: None,
                description: None,
                repeat: SimpleRepeat::Weekly,
                meeting_link: MeetingLinkChoice::Jitsi,
                extra_target_source_ids: vec!["src-work-2".into(), "src-ics".into()],
            })
            .expect("create event");

        assert_eq!(created.source_ids, vec!["src-work", "src-work-2"]);
        assert_eq!(created.meeting_links[0].platform, MeetingPlatform::Jitsi);
        assert!(hub.visible_events().iter().any(|e| e.id == created.id));

        hub.select_event("ev-ro");
        let err = hub
            .rsvp_selected_event(xbabel_core::RsvpStatus::Accepted)
            .expect_err("read-only rsvp must fail");
        assert!(err.to_string().to_lowercase().contains("read-only"));

        let _ = NaiveDate::from_ymd_opt(2026, 12, 2);
    }

    #[test]
    fn rsvp_and_conflict_lookup_work_through_hub_controller() {
        use xbabel_core::RsvpStatus;

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let a = UnifiedEvent {
            id: "ev-a".into(),
            title: "Call A".into(),
            start_epoch_secs: 9 * 3600,
            end_epoch_secs: 10 * 3600,
            read_only: false,
            ..UnifiedEvent::default()
        };
        let b = UnifiedEvent {
            id: "ev-b".into(),
            title: "Call B".into(),
            start_epoch_secs: 9 * 3600 + 1800,
            end_epoch_secs: 10 * 3600 + 1800,
            read_only: false,
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&a).expect("seed a");
        store.upsert_unified_event(&b).expect("seed b");

        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.select_event("ev-a");

        let conflicts = hub.selected_event_conflicts();
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].id, "ev-b");

        hub.rsvp_selected_event(RsvpStatus::Accepted)
            .expect("rsvp accepted");
        assert_eq!(
            hub.selected_event().and_then(|e| e.rsvp_status),
            Some(RsvpStatus::Accepted)
        );
    }

    struct FakeStage {
        opened: std::rc::Rc<std::cell::RefCell<Vec<(AccountId, ContextKind, String)>>>,
        muted: std::rc::Rc<std::cell::RefCell<bool>>,
        closed: std::rc::Rc<std::cell::RefCell<usize>>,
    }

    impl xbabel_stage::MeetingStageController for FakeStage {
        fn open_stage(
            &mut self,
            account_id: &AccountId,
            link: &MeetingLink,
        ) -> Result<(), xbabel_core::ProviderError> {
            self.open_stage_in_context(account_id, ContextKind::Personal, link)
        }

        fn open_stage_in_context(
            &mut self,
            account_id: &AccountId,
            context: ContextKind,
            link: &MeetingLink,
        ) -> Result<(), xbabel_core::ProviderError> {
            self.opened
                .borrow_mut()
                .push((account_id.clone(), context, link.url.clone()));
            Ok(())
        }

        fn toggle_mute(&mut self) -> Result<String, xbabel_core::ProviderError> {
            let mut muted = self.muted.borrow_mut();
            *muted = !*muted;
            Ok(if *muted {
                "muted".to_string()
            } else {
                "unmuted".to_string()
            })
        }

        fn close_stage(&mut self) -> Result<(), xbabel_core::ProviderError> {
            *self.closed.borrow_mut() += 1;
            Ok(())
        }
    }

    #[test]
    fn joins_event_into_stage_tracks_active_state_and_leaves_cleanly() {
        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let muted = std::rc::Rc::new(std::cell::RefCell::new(false));
        let closed = std::rc::Rc::new(std::cell::RefCell::new(0));

        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work-teams".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let ev = UnifiedEvent {
            id: "ev-join".into(),
            title: "Architecture Sync".into(),
            start_epoch_secs: 10_000,
            end_epoch_secs: 11_800,
            source_accounts: vec![AccountId("work-teams".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.microsoft.com/l/meetup-join/arch".into(),
            }],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&ev).expect("seed join event");

        let stage = FakeStage {
            opened: std::rc::Rc::clone(&opened),
            muted: std::rc::Rc::clone(&muted),
            closed: std::rc::Rc::clone(&closed),
        };
        let mut hub = HubController::boot_with_stage(
            config,
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(stage),
        )
        .expect("boot with stage");

        assert!(hub.active_stage().is_none());
        let active = hub
            .join_event_meeting("ev-join", 10_005)
            .expect("join meeting")
            .clone();
        assert_eq!(active.event_id, "ev-join");
        assert_eq!(active.title, "Architecture Sync");
        assert_eq!(active.link.platform, MeetingPlatform::Teams);
        assert_eq!(active.started_epoch_secs, 10_005);
        assert_eq!(opened.borrow().len(), 1);
        assert_eq!(opened.borrow()[0].1, ContextKind::Work);

        let mute_res = hub.toggle_stage_mute().expect("toggle mute");
        assert_eq!(mute_res, "muted");
        assert!(hub.active_stage().unwrap().muted);

        hub.leave_stage().expect("leave stage");
        assert!(hub.active_stage().is_none());
        assert_eq!(*closed.borrow(), 1);
    }

    #[test]
    fn polls_pre_join_reminders_respecting_work_quiet_hours() {
        let mut config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work-cal".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("pers-cal".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        config.work_quiet_hours.enabled = true;
        config.work_quiet_hours.active_start_hour = 8;
        config.work_quiet_hours.active_end_hour = 18;

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let work_ev = UnifiedEvent {
            id: "ev-w".into(),
            title: "Work Standup".into(),
            start_epoch_secs: 20_000,
            end_epoch_secs: 21_800,
            source_accounts: vec![AccountId("work-cal".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/work-standup".into(),
            }],
            ..UnifiedEvent::default()
        };
        let pers_ev = UnifiedEvent {
            id: "ev-p".into(),
            title: "Dentist Call".into(),
            start_epoch_secs: 20_000,
            end_epoch_secs: 21_800,
            source_accounts: vec![AccountId("pers-cal".into())],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&work_ev).unwrap();
        store.upsert_unified_event(&pers_ev).unwrap();

        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

        // At 21:00 only Personal reminder triggers; Work stays silent.
        let due_evening = hub.poll_reminders(19_800, 21);
        assert_eq!(due_evening.len(), 1);
        assert_eq!(due_evening[0].event_id, "ev-p");
        assert_eq!(
            hub.active_reminder().map(|r| r.event_id.as_str()),
            Some("ev-p")
        );

        hub.dismiss_reminder("ev-p");
        assert!(hub.active_reminder().is_none());

        // At 09:00 Work reminder triggers cleanly.
        let due_morning = hub.poll_reminders(19_800, 9);
        assert_eq!(due_morning.len(), 1);
        assert_eq!(due_morning[0].event_id, "ev-w");
    }

    #[test]
    fn command_palette_searches_events_offline_via_fts5_respecting_context() {
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work-cal".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("pers-cal".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let work_arch = UnifiedEvent {
            id: "ev-arch-work".into(),
            title: "Architecture Review".into(),
            start_epoch_secs: 30_000,
            end_epoch_secs: 33_600,
            source_accounts: vec![AccountId("work-cal".into())],
            ..UnifiedEvent::default()
        };
        let pers_arch = UnifiedEvent {
            id: "ev-arch-pers".into(),
            title: "Archery Practice".into(),
            start_epoch_secs: 40_000,
            end_epoch_secs: 43_600,
            source_accounts: vec![AccountId("pers-cal".into())],
            ..UnifiedEvent::default()
        };
        let lunch = UnifiedEvent {
            id: "ev-lunch".into(),
            title: "Team Lunch".into(),
            start_epoch_secs: 50_000,
            end_epoch_secs: 53_600,
            source_accounts: vec![AccountId("work-cal".into())],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&work_arch).unwrap();
        store.upsert_unified_event(&pers_arch).unwrap();
        store.upsert_unified_event(&lunch).unwrap();

        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

        let all_hits = hub.search_palette("arch").expect("search all");
        let event_ids: Vec<&str> = all_hits
            .iter()
            .filter_map(|item| match item {
                PaletteItem::Event { event_id, .. } => Some(event_id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(event_ids, vec!["ev-arch-work", "ev-arch-pers"]);

        hub.set_context_filter(ContextFilter::Work);
        let work_hits = hub.search_palette("arch").expect("search work");
        let work_ids: Vec<&str> = work_hits
            .iter()
            .filter_map(|item| match item {
                PaletteItem::Event { event_id, .. } => Some(event_id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(work_ids, vec!["ev-arch-work"]);

        hub.set_context_filter(ContextFilter::Personal);
        let pers_hits = hub.search_palette("arch").expect("search personal");
        let pers_ids: Vec<&str> = pers_hits
            .iter()
            .filter_map(|item| match item {
                PaletteItem::Event { event_id, .. } => Some(event_id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(pers_ids, vec!["ev-arch-pers"]);

        let sync_hits = hub.search_palette("sync").expect("search sync");
        assert!(sync_hits.iter().any(|item| matches!(
            item,
            PaletteItem::Command {
                action: QuickCommand::SyncNow,
                ..
            }
        )));

        let empty_hits = hub.search_palette("").expect("empty query");
        assert!(
            empty_hits
                .iter()
                .any(|i| matches!(i, PaletteItem::Command { .. }))
        );
        assert!(
            empty_hits
                .iter()
                .any(|i| matches!(i, PaletteItem::Event { .. }))
        );
    }

    #[test]
    fn command_palette_selecting_event_jumps_anchor_date_and_opens_inspector() {
        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let target_dt = Utc.with_ymd_and_hms(2026, 12, 18, 14, 0, 0).unwrap();
        let ev = UnifiedEvent {
            id: "ev-target".into(),
            title: "Year-End Retro".into(),
            start_epoch_secs: target_dt.timestamp(),
            end_epoch_secs: target_dt.timestamp() + 3600,
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&ev).unwrap();

        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Settings);
        hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());

        let hits = hub.search_palette("Retro").expect("search retro");
        let ev_item = hits
            .iter()
            .find(|item| matches!(item, PaletteItem::Event { event_id, .. } if event_id == "ev-target"))
            .expect("found target event");

        let outcome = hub
            .execute_palette_item(ev_item, target_dt.timestamp() - 1000)
            .expect("execute event item");
        assert_eq!(outcome, PaletteOutcome::JumpedToEvent("ev-target".into()));
        assert_eq!(hub.section(), HubSection::Calendar);
        assert_eq!(
            hub.anchor_date(),
            target_dt.with_timezone(&Local).date_naive()
        );
        assert_eq!(
            hub.selected_event().map(|e| e.id.as_str()),
            Some("ev-target")
        );
    }

    #[test]
    fn command_palette_dispatches_quick_commands_including_join_next_meeting() {
        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let muted = std::rc::Rc::new(std::cell::RefCell::new(false));
        let closed = std::rc::Rc::new(std::cell::RefCell::new(0));

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let past_meeting = UnifiedEvent {
            id: "ev-past".into(),
            title: "Past Call".into(),
            start_epoch_secs: 1_000,
            end_epoch_secs: 2_000,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/past".into(),
            }],
            ..UnifiedEvent::default()
        };
        let next_no_link = UnifiedEvent {
            id: "ev-no-link".into(),
            title: "Focus Block".into(),
            start_epoch_secs: 10_100,
            end_epoch_secs: 11_000,
            ..UnifiedEvent::default()
        };
        let next_meeting = UnifiedEvent {
            id: "ev-next".into(),
            title: "Next Sprint Call".into(),
            start_epoch_secs: 10_300,
            end_epoch_secs: 11_500,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::GoogleMeet,
                url: "https://meet.google.com/abc-defg-hij".into(),
            }],
            ..UnifiedEvent::default()
        };
        let later_meeting = UnifiedEvent {
            id: "ev-later".into(),
            title: "Later Sync".into(),
            start_epoch_secs: 12_000,
            end_epoch_secs: 13_000,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/later".into(),
            }],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&past_meeting).unwrap();
        store.upsert_unified_event(&next_no_link).unwrap();
        store.upsert_unified_event(&next_meeting).unwrap();
        store.upsert_unified_event(&later_meeting).unwrap();

        let stage = FakeStage {
            opened: std::rc::Rc::clone(&opened),
            muted,
            closed,
        };
        let mut hub = HubController::boot_with_stage(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(stage),
        )
        .expect("boot with stage");

        let join_cmd = PaletteItem::Command {
            id: "cmd-join-next",
            label: "Nächstes Meeting beitreten",
            hint: "Smart-Join",
            action: QuickCommand::JoinNextMeeting,
        };
        assert_eq!(
            hub.execute_palette_item(&join_cmd, 10_000).unwrap(),
            PaletteOutcome::JoinedMeeting("ev-next".into())
        );
        assert_eq!(
            hub.active_stage().map(|s| s.event_id.as_str()),
            Some("ev-next")
        );

        let switch_cmd = PaletteItem::Command {
            id: "cmd-ctx-work",
            label: "Kontext: Arbeit",
            hint: "Kontext",
            action: QuickCommand::SwitchContext(ContextFilter::Work),
        };
        assert_eq!(
            hub.execute_palette_item(&switch_cmd, 10_000).unwrap(),
            PaletteOutcome::SwitchedContext(ContextFilter::Work)
        );
        assert_eq!(hub.context_filter(), ContextFilter::Work);

        let sync_cmd = PaletteItem::Command {
            id: "cmd-sync",
            label: "Jetzt syncen",
            hint: "Kalender",
            action: QuickCommand::SyncNow,
        };
        assert_eq!(
            hub.execute_palette_item(&sync_cmd, 10_000).unwrap(),
            PaletteOutcome::TriggerSync
        );

        let new_cmd = PaletteItem::Command {
            id: "cmd-new",
            label: "Neuer Termin",
            hint: "Kalender",
            action: QuickCommand::NewEvent,
        };
        assert_eq!(
            hub.execute_palette_item(&new_cmd, 10_000).unwrap(),
            PaletteOutcome::OpenNewEventEditor
        );

        let today_cmd = PaletteItem::Command {
            id: "cmd-today",
            label: "Heute",
            hint: "Navigation",
            action: QuickCommand::JumpToday,
        };
        assert_eq!(
            hub.execute_palette_item(&today_cmd, 10_000).unwrap(),
            PaletteOutcome::JumpedToday
        );
    }

    #[test]
    fn adds_google_sources_storing_refresh_token_only_in_secret_store_and_creates_meet_event() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;
        use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret, google_secret_key};

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock gcal server");
        let port = listener.local_addr().unwrap().port();
        let base_url = format!("http://127.0.0.1:{port}");

        let srv = thread::spawn(move || {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = [0u8; 8192];
                let n = stream.read(&mut buf).unwrap();
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let first_line = req.lines().next().unwrap_or("");

                let body = if first_line.contains("/token") {
                    serde_json::json!({
                        "access_token": "ya29.mock-access",
                        "expires_in": 3600,
                        "token_type": "Bearer"
                    })
                    .to_string()
                } else {
                    serde_json::json!({
                        "id": "g-ev-ctrl-1",
                        "hangoutLink": "https://meet.google.com/ctrl-meet-xyz"
                    })
                    .to_string()
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(resp.as_bytes()).unwrap();
            }
        });

        let dir = tempfile::tempdir().expect("tempdir");
        let config_path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(config_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");

        let oauth_secret = GoogleOAuthSecret {
            client_id: "gcal-client-id".into(),
            client_secret: Some("super-secret-client-secret".into()),
            refresh_token: "1//super-secret-refresh-token".into(),
            token_endpoint: Some(format!("{base_url}/token")),
        };
        let discovered = vec![GoogleCalendarInfo {
            id: "primary".into(),
            summary: "Google Arbeit".into(),
            primary: true,
            writable: true,
            background_color: Some("#4285F4".into()),
        }];

        let added = hub
            .add_google_calendar_sources(
                "Google Work".into(),
                Some("joe@work.example".into()),
                ContextKind::Work,
                &oauth_secret,
                &base_url,
                discovered,
            )
            .expect("add google sources");
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].kind, CalendarSourceKind::GoogleCalendar);

        let config_text = std::fs::read_to_string(&config_path).expect("read config.toml");
        assert!(!config_text.contains("super-secret-refresh-token"));
        assert!(!config_text.contains("super-secret-client-secret"));

        let acc_id = &added[0].account_id;
        let stored_secret = hub
            .secrets()
            .get_secret(&google_secret_key(acc_id))
            .unwrap()
            .expect("secret stored");
        assert!(stored_secret.contains("super-secret-refresh-token"));

        hub.set_context_filter(ContextFilter::Work);
        let start = Utc
            .with_ymd_and_hms(2026, 12, 4, 15, 0, 0)
            .unwrap()
            .timestamp();
        let created = hub
            .create_event(EventDraft {
                title: "Google Meet Design".into(),
                start_epoch_secs: start,
                end_epoch_secs: start + 1800,
                location: None,
                description: None,
                repeat: SimpleRepeat::None,
                meeting_link: MeetingLinkChoice::GoogleMeet,
                extra_target_source_ids: Vec::new(),
            })
            .expect("create google meet event");

        srv.join().unwrap();
        assert_eq!(
            created.meeting_links.first().map(|l| l.platform),
            Some(MeetingPlatform::GoogleMeet)
        );
        assert_eq!(
            created.meeting_links.first().map(|l| l.url.as_str()),
            Some("https://meet.google.com/ctrl-meet-xyz")
        );
    }

    #[test]
    fn connects_dual_teams_org_and_personal_accounts_and_routes_join_to_matching_partition() {
        use xbabel_teams::TeamsAccountKind;

        let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let muted = std::rc::Rc::new(std::cell::RefCell::new(false));
        let closed = std::rc::Rc::new(std::cell::RefCell::new(0));

        let dir = tempfile::tempdir().expect("tempdir");
        let config_path = dir.path().join("config.toml");
        let mut store = SqliteHubStore::open_in_memory().expect("open store");

        let org_ev = UnifiedEvent {
            id: "ev-teams-org".into(),
            title: "Enterprise Townhall".into(),
            start_epoch_secs: 10_000,
            end_epoch_secs: 11_800,
            source_accounts: vec![AccountId("cal:work".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.microsoft.com/l/meetup-join/org-room".into(),
            }],
            ..UnifiedEvent::default()
        };
        let pers_ev = UnifiedEvent {
            id: "ev-teams-pers".into(),
            title: "Family Weekend Catchup".into(),
            start_epoch_secs: 20_000,
            end_epoch_secs: 21_800,
            source_accounts: vec![AccountId("cal:pers".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: "https://teams.live.com/meet/pers-room".into(),
            }],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&org_ev).unwrap();
        store.upsert_unified_event(&pers_ev).unwrap();

        let stage = FakeStage {
            opened: std::rc::Rc::clone(&opened),
            muted,
            closed,
        };
        let mut hub = HubController::boot_with_stage(
            HubConfig {
                accounts: vec![
                    AccountConfig {
                        id: AccountId("cal:work".into()),
                        display_name: "Cal Work".into(),
                        provider: ProviderKind::ExternalPlugin("caldav".into()),
                        context: ContextKind::Work,
                    },
                    AccountConfig {
                        id: AccountId("cal:pers".into()),
                        display_name: "Cal Pers".into(),
                        provider: ProviderKind::ExternalPlugin("caldav".into()),
                        context: ContextKind::Personal,
                    },
                ],
                ..HubConfig::default()
            },
            Some(config_path.clone()),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
            Box::new(stage),
        )
        .expect("boot with stage");

        let org_spec = hub
            .add_teams_account("Teams Contoso", TeamsAccountKind::Org, ContextKind::Work)
            .expect("add teams org");
        let pers_spec = hub
            .add_teams_account(
                "Teams Privat",
                TeamsAccountKind::Personal,
                ContextKind::Personal,
            )
            .expect("add teams personal");

        assert!(org_spec.account_id.0.starts_with("teams:org:"));
        assert!(pers_spec.account_id.0.starts_with("teams:personal:"));
        assert_ne!(org_spec.partition_name, pers_spec.partition_name);

        let cfg_raw = std::fs::read_to_string(&config_path).unwrap();
        assert!(!cfg_raw.contains("msal.cache.encryption"));

        hub.join_event_meeting("ev-teams-org", 10_000).unwrap();
        hub.join_event_meeting("ev-teams-pers", 20_000).unwrap();

        let joins = opened.borrow();
        assert_eq!(joins.len(), 2);
        assert_eq!(joins[0].0, org_spec.account_id);
        assert_eq!(joins[0].1, ContextKind::Work);
        assert_eq!(joins[1].0, pers_spec.account_id);
        assert_eq!(joins[1].1, ContextKind::Personal);
    }

    #[test]
    fn rsvp_selected_event_dispatches_patch_to_google_calendar_source() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::{Arc, Mutex};
        use std::thread;
        use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock gcal rsvp");
        let port = listener.local_addr().unwrap().port();
        let base_url = format!("http://127.0.0.1:{port}");
        let requests = Arc::new(Mutex::new(Vec::<String>::new()));
        let req_clone = Arc::clone(&requests);

        let srv = thread::spawn(move || {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = [0u8; 8192];
                let n = stream.read(&mut buf).unwrap();
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let first_line = req.lines().next().unwrap_or("").to_string();
                req_clone.lock().unwrap().push(req);

                let body = if first_line.contains("/token") {
                    serde_json::json!({
                        "access_token": "ya29.mock",
                        "expires_in": 3600,
                        "token_type": "Bearer"
                    })
                    .to_string()
                } else {
                    serde_json::json!({ "id": "g-rsvp-1", "status": "confirmed" }).to_string()
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(resp.as_bytes()).unwrap();
            }
        });

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let ev = UnifiedEvent {
            id: "ev-gcal-rsvp".into(),
            ical_uid: Some("uid-rsvp@google".into()),
            title: "Google Invite".into(),
            start_epoch_secs: 100_000,
            end_epoch_secs: 103_600,
            source_accounts: vec![AccountId("google-1".into())],
            source_ids: vec!["src-google-1".into()],
            remote_href: Some(format!("{base_url}/calendars/primary/events/g-rsvp-1")),
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&ev).unwrap();

        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.add_google_calendar_sources(
            "Google".into(),
            Some("joe@example.com".into()),
            ContextKind::Work,
            &GoogleOAuthSecret {
                client_id: "cid".into(),
                client_secret: None,
                refresh_token: "rt".into(),
                token_endpoint: Some(format!("{base_url}/token")),
            },
            &base_url,
            vec![GoogleCalendarInfo {
                id: "primary".into(),
                summary: "Main".into(),
                primary: true,
                writable: true,
                background_color: None,
            }],
        )
        .unwrap();

        hub.select_event("ev-gcal-rsvp");
        hub.rsvp_selected_event(RsvpStatus::Accepted)
            .expect("rsvp google event");

        srv.join().unwrap();
        let captured = requests.lock().unwrap();
        assert!(captured.iter().any(|r| {
            r.starts_with("PATCH ")
                && r.contains("/calendars/primary/events/g-rsvp-1")
                && r.contains("\"responseStatus\":\"accepted\"")
        }));
    }

    #[test]
    fn teams_session_holds_the_partition_so_the_stage_does_not_spawn() {
        use std::time::Duration;
        use xbabel_core::{
            ChromiumProfileLock, MeetingLink, MeetingPlatform, RecordingProcessSpawner,
        };
        use xbabel_stage::MeetingStageController;
        use xbabel_stage::chromium::ChromiumStageController;
        use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager};
        use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

        let dir = tempfile::tempdir().expect("profile dir");
        let lock = std::sync::Arc::new(std::sync::Mutex::new(ChromiumProfileLock::default()));
        let teams_spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let stage_spawn = RecordingProcessSpawner::with_binary("chromium-test");
        let mut teams = TeamsSessionManager::with_runtime(
            dir.path().to_path_buf(),
            lock.clone(),
            Box::new(teams_spawn.clone()),
            Duration::ZERO,
        );
        let mut stage = ChromiumStageController::with_runtime(
            dir.path().to_path_buf(),
            lock,
            Box::new(stage_spawn.clone()),
        );
        let account = AccountId("teams:org:1".into());
        teams
            .start_session(
                &TeamsSessionSpec {
                    account_id: account.clone(),
                    context: ContextKind::Work,
                    kind: TeamsAccountKind::Org,
                    partition_name: "teams-org-1".into(),
                },
                TeamsLaunchMode::Headless,
            )
            .expect("start teams");

        let err = stage
            .open_stage_in_context(
                &account,
                ContextKind::Work,
                &MeetingLink {
                    platform: MeetingPlatform::Jitsi,
                    url: "https://meet.jit.si/room".into(),
                },
            )
            .expect_err("partition busy");
        assert!(err.to_string().contains("bereits"));
        assert_eq!(teams_spawn.commands().len(), 1);
        assert!(
            teams_spawn.commands()[0]
                .args
                .iter()
                .any(|arg| arg == "--headless=new")
        );
        assert!(stage_spawn.commands().is_empty());
    }
}
