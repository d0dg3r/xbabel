use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use xbabel_calendar::caldav::DiscoveredCalendar;
use xbabel_calendar::sync::{
    SYNC_INTERVAL_SECS, SourceSyncError, SyncReport, caldav_secret_key, sync_calendar_sources,
};
use xbabel_core::{
    AccountId, CalendarSourceKind, ContextFilter, ContextKind, ProviderKind, UnifiedEvent,
};
use xbabel_store::{
    AccountConfig, CalendarSourceConfig, HubConfig, HubStore, InMemorySecretStore, SecretStore,
    StoreError, save_config,
};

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

pub struct HubController {
    config: HubConfig,
    config_path: Option<PathBuf>,
    store: Box<dyn HubStore>,
    secrets: Box<dyn SecretStore>,
    section: HubSection,
    context_filter: ContextFilter,
    calendar_view: CalendarView,
    cached_events: Vec<UnifiedEvent>,
    selected_event_id: Option<String>,
    last_sync_epoch_secs: Option<i64>,
    last_sync_errors: Vec<SourceSyncError>,
}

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

    pub fn boot_with_secrets(
        config: HubConfig,
        config_path: Option<PathBuf>,
        store: Box<dyn HubStore>,
        secrets: Box<dyn SecretStore>,
    ) -> Result<Self, StoreError> {
        let cached_events = store.list_events_in_range(i64::MIN / 2, i64::MAX / 2)?;
        Ok(Self {
            config,
            config_path,
            store,
            secrets,
            section: HubSection::Calendar,
            context_filter: ContextFilter::All,
            calendar_view: CalendarView::Week,
            cached_events,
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

    pub fn calendar_view(&self) -> CalendarView {
        self.calendar_view
    }

    pub fn set_calendar_view(&mut self, view: CalendarView) {
        self.calendar_view = view;
    }

    pub fn visible_events(&self) -> Vec<&UnifiedEvent> {
        let account_contexts: HashMap<&AccountId, ContextKind> = self
            .config
            .accounts
            .iter()
            .map(|acc| (&acc.id, acc.context))
            .collect();
        let disabled_sources: HashSet<&str> = self
            .config
            .calendar_sources
            .iter()
            .filter(|s| !s.enabled)
            .map(|s| s.id.as_str())
            .collect();
        let known_sources: HashSet<&str> = self
            .config
            .calendar_sources
            .iter()
            .map(|s| s.id.as_str())
            .collect();

        self.cached_events
            .iter()
            .filter(|ev| {
                if !ev.source_ids.is_empty()
                    && ev.source_ids.iter().all(|id| known_sources.contains(id.as_str()))
                    && ev.source_ids.iter().all(|id| disabled_sources.contains(id.as_str()))
                {
                    return false;
                }

                if self.context_filter == ContextFilter::All {
                    return true;
                }
                if ev.source_accounts.is_empty() {
                    return true;
                }
                ev.source_accounts.iter().any(|acc_id| {
                    account_contexts
                        .get(acc_id)
                        .copied()
                        .is_some_and(|ctx| self.context_filter.matches(ctx))
                })
            })
            .collect()
    }

    pub fn select_event(&mut self, event_id: &str) {
        if self.visible_events().iter().any(|ev| ev.id == event_id) {
            self.selected_event_id = Some(event_id.to_string());
        } else {
            self.selected_event_id = None;
        }
    }

    pub fn selected_event(&self) -> Option<&UnifiedEvent> {
        let id = self.selected_event_id.as_deref()?;
        self.visible_events().into_iter().find(|ev| ev.id == id)
    }

    pub fn add_ics_source(
        &mut self,
        name: &str,
        url: &str,
        context: ContextKind,
        color_hex: &str,
    ) -> Result<String, StoreError> {
        let idx = self.config.calendar_sources.len() + 1;
        let account_id = AccountId(format!("ics-{idx}"));
        let source_id = format!("src-ics-{idx}");

        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: name.to_string(),
            provider: ProviderKind::ExternalPlugin("ics".into()),
            context,
        });
        self.config.calendar_sources.push(CalendarSourceConfig {
            id: source_id.clone(),
            account_id,
            kind: CalendarSourceKind::IcsFeed,
            context,
            name: name.to_string(),
            color_hex: color_hex.to_string(),
            enabled: true,
            writable: false,
            url: url.trim().to_string(),
            username: None,
        });
        self.persist_config()?;
        Ok(source_id)
    }

    pub fn add_caldav_sources(
        &mut self,
        display_name: &str,
        username: &str,
        password: &str,
        context: ContextKind,
        calendars: Vec<DiscoveredCalendar>,
    ) -> Result<Vec<String>, StoreError> {
        let idx = self.config.accounts.len() + 1;
        let account_id = AccountId(format!("caldav-{idx}"));
        let secret_key = caldav_secret_key(&account_id);
        self.secrets.set_secret(&secret_key, password)?;

        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: display_name.to_string(),
            provider: ProviderKind::ExternalPlugin("caldav".into()),
            context,
        });

        let mut added_ids = Vec::new();
        for cal in calendars {
            let src_idx = self.config.calendar_sources.len() + 1;
            let source_id = format!("src-caldav-{src_idx}");
            self.config.calendar_sources.push(CalendarSourceConfig {
                id: source_id.clone(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::CalDav,
                context,
                name: cal.name,
                color_hex: cal.color_hex,
                enabled: true,
                writable: cal.writable,
                url: cal.url,
                username: Some(username.to_string()),
            });
            added_ids.push(source_id);
        }
        self.persist_config()?;
        Ok(added_ids)
    }

    pub fn toggle_calendar_source(&mut self, source_id: &str, enabled: bool) -> Result<(), StoreError> {
        let src = self
            .config
            .calendar_sources
            .iter_mut()
            .find(|s| s.id == source_id)
            .ok_or_else(|| StoreError::new(format!("unknown source {source_id}")))?;
        src.enabled = enabled;
        self.persist_config()
    }

    pub fn set_source_color(&mut self, source_id: &str, color_hex: &str) -> Result<(), StoreError> {
        let src = self
            .config
            .calendar_sources
            .iter_mut()
            .find(|s| s.id == source_id)
            .ok_or_else(|| StoreError::new(format!("unknown source {source_id}")))?;
        src.color_hex = color_hex.to_string();
        self.persist_config()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn sync_now(&mut self, now_epoch_secs: i64) -> Result<SyncReport, StoreError> {
        let report =
            sync_calendar_sources(&self.config, &*self.secrets, &mut *self.store, now_epoch_secs)?;
        self.last_sync_epoch_secs = Some(now_epoch_secs);
        self.last_sync_errors = report.errors.clone();
        self.refresh_from_store()?;
        Ok(report)
    }

    pub fn apply_fetched_sync(
        &mut self,
        events: Vec<UnifiedEvent>,
        synced_sources: usize,
        errors: Vec<SourceSyncError>,
        now_epoch_secs: i64,
    ) -> Result<SyncReport, StoreError> {
        let mut upserted_events = 0usize;
        for ev in &events {
            self.store.upsert_unified_event(ev)?;
            upserted_events += 1;
        }
        self.last_sync_epoch_secs = Some(now_epoch_secs);
        self.last_sync_errors = errors.clone();
        self.refresh_from_store()?;
        Ok(SyncReport {
            synced_sources,
            upserted_events,
            errors,
        })
    }

    pub fn last_sync_errors(&self) -> &[SourceSyncError] {
        &self.last_sync_errors
    }

    #[allow(dead_code)]
    pub fn is_sync_due(&self, now_epoch_secs: i64) -> bool {
        match self.last_sync_epoch_secs {
            Some(last) => now_epoch_secs.saturating_sub(last) >= SYNC_INTERVAL_SECS as i64,
            None => true,
        }
    }

    fn refresh_from_store(&mut self) -> Result<(), StoreError> {
        self.cached_events = self.store.list_events_in_range(i64::MIN / 2, i64::MAX / 2)?;
        Ok(())
    }

    fn persist_config(&self) -> Result<(), StoreError> {
        if let Some(path) = &self.config_path {
            save_config(path, &self.config)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::{AccountId, CalendarSourceKind, ContextFilter, ContextKind, ProviderKind, UnifiedEvent};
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
        store.upsert_unified_event(&personal_ev).expect("upsert personal");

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

        hub.toggle_calendar_source(&ics_id, false).expect("disable ics");
        assert!(!hub.config().calendar_sources[0].enabled);
        hub.toggle_calendar_source(&ics_id, true).expect("enable ics");
        hub.set_source_color(&ics_id, "#FB923C").expect("set color");
        assert_eq!(hub.config().calendar_sources[0].color_hex, "#FB923C");

        // Disable CalDAV source so sync_now only fetches our local mock ICS server.
        let caldav_id = hub.config().calendar_sources[1].id.clone();
        hub.toggle_calendar_source(&caldav_id, false).expect("disable caldav");

        let now = chrono::Utc::now().timestamp();
        let report = hub.sync_now(now).expect("sync_now");
        handle.join().expect("mock join");
        assert_eq!(report.synced_sources, 1);
        assert!(hub.visible_events().iter().any(|e| e.title == "Synced Holiday"));

        // Toggling the source off hides its events immediately.
        hub.toggle_calendar_source(&ics_id, false).expect("disable ics");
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
}
