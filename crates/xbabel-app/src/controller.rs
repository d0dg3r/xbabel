use chrono::{DateTime, Datelike, Duration, Local, Months, NaiveDate, TimeZone, Utc, Weekday};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use xbabel_calendar::caldav::{CalDavEventWrite, DiscoveredCalendar};
use xbabel_calendar::google::{
    GoogleCalendarInfo, GoogleEventWrite, GoogleOAuthSecret, google_calendar_source_url,
    google_secret_key,
};
use xbabel_calendar::layout::{SimpleRepeat, conflicting_events, generate_jitsi_room_url};
use xbabel_calendar::outlook::{
    OUTLOOK_GRAPH_API_BASE, OutlookEventWrite, outlook_calendar_source_url,
};
use xbabel_calendar::sync::{
    SYNC_INTERVAL_SECS, SourceSyncError, SyncReport, caldav_secret_key, rsvp_on_source,
    sync_calendar_sources, write_event_to_source, write_google_event_to_source,
    write_outlook_event_to_source,
};
use xbabel_core::{
    AccountId, CalendarSourceKind, ContextFilter, ContextKind, MeetingLink, MeetingPlatform,
    ProviderError, ProviderKind, RsvpStatus, UnifiedEvent, detect_meeting_platform,
};
use xbabel_stage::chromium::stage_partition_name;
use xbabel_stage::reminders::{DueReminder, QuietHoursWindow, ReminderScheduler};
use xbabel_stage::MeetingStageController;
use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};
use xbabel_store::{
    AccountConfig, CalendarSourceConfig, HubConfig, HubStore, InMemorySecretStore, SecretStore,
    StoreError, save_config,
};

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

    pub fn anchor_date(&self) -> NaiveDate {
        self.anchor_date
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set_anchor_date(&mut self, date: NaiveDate) {
        self.anchor_date = date;
    }

    pub fn step_period(&mut self, delta: i32) {
        self.anchor_date = match self.calendar_view {
            CalendarView::Day | CalendarView::Agenda => {
                self.anchor_date + Duration::days(i64::from(delta))
            }
            CalendarView::Week => self.anchor_date + Duration::days(i64::from(delta) * 7),
            CalendarView::Month => {
                let first = NaiveDate::from_ymd_opt(self.anchor_date.year(), self.anchor_date.month(), 1)
                    .unwrap_or(self.anchor_date);
                if delta >= 0 {
                    first
                        .checked_add_months(Months::new(delta as u32))
                        .unwrap_or(first)
                } else {
                    first
                        .checked_sub_months(Months::new((-delta) as u32))
                        .unwrap_or(first)
                }
            }
        };
    }

    pub fn jump_today(&mut self) {
        self.anchor_date = Local::now().date_naive();
    }

    pub fn events_for_active_view(&self) -> Vec<&UnifiedEvent> {
        let visible = self.visible_events();
        let (range_start, range_end) = self.active_date_range();

        visible
            .into_iter()
            .filter(|ev| {
                if let Some(day_str) = &ev.all_day_date
                    && let Ok(start_d) = NaiveDate::parse_from_str(day_str, "%Y-%m-%d")
                {
                    let end_d = ev
                        .all_day_end_date
                        .as_deref()
                        .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
                        .unwrap_or_else(|| start_d + Duration::days(1));
                    return match range_end {
                        Some(r_end) => start_d <= r_end && end_d > range_start,
                        None => end_d > range_start,
                    };
                }

                let start_ts = range_start
                    .and_hms_opt(0, 0, 0)
                    .map(|ndt| Utc.from_utc_datetime(&ndt).timestamp())
                    .unwrap_or(0);
                match range_end {
                    Some(r_end) => {
                        let end_ts = r_end
                            .and_hms_opt(23, 59, 59)
                            .map(|ndt| Utc.from_utc_datetime(&ndt).timestamp())
                            .unwrap_or(i64::MAX);
                        ev.end_epoch_secs >= start_ts && ev.start_epoch_secs <= end_ts
                    }
                    None => ev.end_epoch_secs >= start_ts,
                }
            })
            .collect()
    }

    pub fn active_date_range(&self) -> (NaiveDate, Option<NaiveDate>) {
        match self.calendar_view {
            CalendarView::Day => (self.anchor_date, Some(self.anchor_date)),
            CalendarView::Week => {
                let week = self.anchor_date.week(Weekday::Mon);
                (week.first_day(), Some(week.last_day()))
            }
            CalendarView::Month => {
                let start = NaiveDate::from_ymd_opt(self.anchor_date.year(), self.anchor_date.month(), 1)
                    .unwrap_or(self.anchor_date);
                let next_month = start.checked_add_months(Months::new(1)).unwrap_or(start);
                let end = next_month - Duration::days(1);
                (start, Some(end))
            }
            CalendarView::Agenda => (self.anchor_date, None),
        }
    }

    pub fn selected_event_conflicts(&self) -> Vec<&UnifiedEvent> {
        let Some(selected) = self.selected_event() else {
            return Vec::new();
        };
        let visible = self.visible_events();
        conflicting_events(selected, &visible)
    }

    pub fn writable_sources_for_active_context(&self) -> Vec<&CalendarSourceConfig> {
        self.config
            .calendar_sources
            .iter()
            .filter(|s| s.enabled && s.writable && self.context_filter.matches(s.context))
            .collect()
    }

    pub fn create_event(&mut self, draft: EventDraft) -> Result<UnifiedEvent, StoreError> {
        let targets = self.resolve_write_targets(&draft.extra_target_source_ids);
        let source_ids: Vec<String> = targets.iter().map(|s| s.id.clone()).collect();
        let mut source_accounts: Vec<AccountId> = Vec::new();
        for src in &targets {
            if !source_accounts.contains(&src.account_id) {
                source_accounts.push(src.account_id.clone());
            }
        }

        let stamp = Utc::now().timestamp_nanos_opt().unwrap_or(draft.start_epoch_secs);
        let uid = format!("xbabel-{}@xbabel.local", stamp.abs());

        let mut meeting_links = Vec::new();
        let mut location = draft.location.clone();
        match &draft.meeting_link {
            MeetingLinkChoice::None => {}
            MeetingLinkChoice::Jitsi => {
                let url = generate_jitsi_room_url(
                    &self.config.default_jitsi_base_url,
                    &draft.title,
                    stamp.unsigned_abs(),
                );
                if location.as_deref().unwrap_or("").is_empty() {
                    location = Some(url.clone());
                }
                meeting_links.push(MeetingLink {
                    platform: MeetingPlatform::Jitsi,
                    url,
                });
            }
            MeetingLinkChoice::GoogleMeet | MeetingLinkChoice::TeamsMeeting => {}
            MeetingLinkChoice::Custom(raw) => {
                let trimmed = raw.trim().to_string();
                if !trimmed.is_empty() {
                    if location.as_deref().unwrap_or("").is_empty() {
                        location = Some(trimmed.clone());
                    }
                    let platform = detect_meeting_platform(&trimmed).unwrap_or(MeetingPlatform::Jitsi);
                    meeting_links.push(MeetingLink {
                        platform,
                        url: trimmed,
                    });
                }
            }
        }

        let want_meet = draft.meeting_link == MeetingLinkChoice::GoogleMeet;
        let mut remote_href = None;
        let mut etag = None;
        for src in &targets {
            if src.kind == CalendarSourceKind::CalDav && !src.url.is_empty() {
                let write = CalDavEventWrite {
                    uid: uid.clone(),
                    title: draft.title.clone(),
                    start_epoch_secs: draft.start_epoch_secs,
                    end_epoch_secs: draft.end_epoch_secs,
                    description: draft.description.clone(),
                    location: location.clone(),
                    attendee_email: src.username.clone(),
                    rsvp_status: None,
                    remote_href: None,
                    rrule: draft.repeat.to_rrule().map(ToString::to_string),
                };
                match write_event_to_source(src, &*self.secrets, &write) {
                    Ok(new_etag) => {
                        if remote_href.is_none() {
                            remote_href =
                                Some(format!("{}/{}.ics", src.url.trim_end_matches('/'), uid));
                            etag = new_etag;
                        }
                    }
                    Err(msg) => {
                        self.last_sync_errors.push(SourceSyncError {
                            source_id: src.id.clone(),
                            source_name: src.name.clone(),
                            message: msg,
                        });
                    }
                }
            } else if src.kind == CalendarSourceKind::GoogleCalendar && !src.url.is_empty() {
                let g_write = GoogleEventWrite {
                    event_id: None,
                    ical_uid: uid.clone(),
                    title: draft.title.clone(),
                    start_epoch_secs: draft.start_epoch_secs,
                    end_epoch_secs: draft.end_epoch_secs,
                    description: draft.description.clone(),
                    location: location.clone(),
                    create_meet_link: want_meet,
                };
                match write_google_event_to_source(src, &*self.secrets, &g_write) {
                    Ok(res) => {
                        if remote_href.is_none() {
                            remote_href = Some(res.remote_href);
                        }
                        if let Some(meet_url) = res.meet_url
                            && !meeting_links.iter().any(|l| l.url == meet_url)
                        {
                            if location.as_deref().unwrap_or("").is_empty() {
                                location = Some(meet_url.clone());
                            }
                            meeting_links.push(MeetingLink {
                                platform: MeetingPlatform::GoogleMeet,
                                url: meet_url,
                            });
                        }
                    }
                    Err(msg) => {
                        self.last_sync_errors.push(SourceSyncError {
                            source_id: src.id.clone(),
                            source_name: src.name.clone(),
                            message: msg,
                        });
                    }
                }
            } else if src.kind == CalendarSourceKind::OutlookTeams && !src.url.is_empty() {
                let want_teams = draft.meeting_link == MeetingLinkChoice::TeamsMeeting;
                let o_write = OutlookEventWrite {
                    event_id: None,
                    title: draft.title.clone(),
                    start_epoch_secs: draft.start_epoch_secs,
                    end_epoch_secs: draft.end_epoch_secs,
                    description: draft.description.clone(),
                    location: location.clone(),
                    create_teams_meeting: want_teams,
                };
                match write_outlook_event_to_source(src, &*self.secrets, &o_write) {
                    Ok(res) => {
                        if remote_href.is_none() {
                            remote_href = Some(res.remote_href);
                        }
                        if let Some(join_url) = res.teams_join_url
                            && !meeting_links.iter().any(|l| l.url == join_url)
                        {
                            if location.as_deref().unwrap_or("").is_empty() {
                                location = Some(join_url.clone());
                            }
                            meeting_links.push(MeetingLink {
                                platform: MeetingPlatform::Teams,
                                url: join_url,
                            });
                        }
                    }
                    Err(msg) => {
                        self.last_sync_errors.push(SourceSyncError {
                            source_id: src.id.clone(),
                            source_name: src.name.clone(),
                            message: msg,
                        });
                    }
                }
            }
        }

        let event = UnifiedEvent {
            id: uid.clone(),
            ical_uid: Some(uid),
            title: draft.title,
            start_epoch_secs: draft.start_epoch_secs,
            end_epoch_secs: draft.end_epoch_secs,
            all_day_date: None,
            all_day_end_date: None,
            description: draft.description,
            location,
            source_accounts,
            source_ids,
            read_only: false,
            rsvp_status: None,
            remote_href,
            etag,
            meeting_links,
        };

        self.store.upsert_unified_event(&event)?;
        self.refresh_from_store()?;
        self.selected_event_id = Some(event.id.clone());
        Ok(event)
    }

    pub fn update_event(
        &mut self,
        event_id: &str,
        draft: EventDraft,
    ) -> Result<UnifiedEvent, StoreError> {
        let existing = self
            .cached_events
            .iter()
            .find(|e| e.id == event_id)
            .cloned()
            .ok_or_else(|| StoreError::new(format!("event {event_id} not found")))?;

        if existing.read_only {
            return Err(StoreError::new(
                "Event is read-only and cannot be modified",
            ));
        }

        let mut updated = existing;
        updated.title = draft.title;
        updated.start_epoch_secs = draft.start_epoch_secs;
        updated.end_epoch_secs = draft.end_epoch_secs;
        updated.location = draft.location;
        updated.description = draft.description;

        match &draft.meeting_link {
            MeetingLinkChoice::None => {}
            MeetingLinkChoice::Jitsi => {
                let stamp = Utc::now().timestamp_nanos_opt().unwrap_or(draft.start_epoch_secs);
                let url = generate_jitsi_room_url(
                    &self.config.default_jitsi_base_url,
                    &updated.title,
                    stamp.unsigned_abs(),
                );
                updated.meeting_links = vec![MeetingLink {
                    platform: MeetingPlatform::Jitsi,
                    url,
                }];
            }
            MeetingLinkChoice::GoogleMeet | MeetingLinkChoice::TeamsMeeting => {}
            MeetingLinkChoice::Custom(raw) => {
                let trimmed = raw.trim().to_string();
                if !trimmed.is_empty() {
                    let platform = detect_meeting_platform(&trimmed).unwrap_or(MeetingPlatform::Jitsi);
                    updated.meeting_links = vec![MeetingLink {
                        platform,
                        url: trimmed,
                    }];
                }
            }
        }

        let want_meet = draft.meeting_link == MeetingLinkChoice::GoogleMeet;
        let uid = updated.ical_uid.clone().unwrap_or_else(|| updated.id.clone());
        let target_src_ids = updated.source_ids.clone();
        for src_id in &target_src_ids {
            if let Some(src) = self.config.calendar_sources.iter().find(|s| &s.id == src_id)
                && src.writable
                && !src.url.is_empty()
            {
                if src.kind == CalendarSourceKind::CalDav {
                    let write = CalDavEventWrite {
                        uid: uid.clone(),
                        title: updated.title.clone(),
                        start_epoch_secs: updated.start_epoch_secs,
                        end_epoch_secs: updated.end_epoch_secs,
                        description: updated.description.clone(),
                        location: updated.location.clone(),
                        attendee_email: src.username.clone(),
                        rsvp_status: updated.rsvp_status,
                        remote_href: updated.remote_href.clone(),
                        rrule: draft.repeat.to_rrule().map(ToString::to_string),
                    };
                    if let Err(msg) = write_event_to_source(src, &*self.secrets, &write) {
                        self.last_sync_errors.push(SourceSyncError {
                            source_id: src.id.clone(),
                            source_name: src.name.clone(),
                            message: msg,
                        });
                    }
                } else if src.kind == CalendarSourceKind::GoogleCalendar {
                    let event_id = updated
                        .remote_href
                        .as_deref()
                        .and_then(|href| href.rsplit_once("/events/").map(|(_, id)| id.to_string()));
                    let g_write = GoogleEventWrite {
                        event_id,
                        ical_uid: uid.clone(),
                        title: updated.title.clone(),
                        start_epoch_secs: updated.start_epoch_secs,
                        end_epoch_secs: updated.end_epoch_secs,
                        description: updated.description.clone(),
                        location: updated.location.clone(),
                        create_meet_link: want_meet,
                    };
                    match write_google_event_to_source(src, &*self.secrets, &g_write) {
                        Ok(res) => {
                            updated.remote_href = Some(res.remote_href);
                            if let Some(meet_url) = res.meet_url
                                && !updated.meeting_links.iter().any(|l| l.url == meet_url)
                            {
                                updated.meeting_links.push(MeetingLink {
                                    platform: MeetingPlatform::GoogleMeet,
                                    url: meet_url,
                                });
                            }
                        }
                        Err(msg) => {
                            self.last_sync_errors.push(SourceSyncError {
                                source_id: src.id.clone(),
                                source_name: src.name.clone(),
                                message: msg,
                            });
                        }
                    }
                } else if src.kind == CalendarSourceKind::OutlookTeams {
                    let event_id = updated
                        .remote_href
                        .as_deref()
                        .and_then(|href| href.rsplit_once("/events/").map(|(_, id)| id.to_string()));
                    let o_write = OutlookEventWrite {
                        event_id,
                        title: updated.title.clone(),
                        start_epoch_secs: updated.start_epoch_secs,
                        end_epoch_secs: updated.end_epoch_secs,
                        description: updated.description.clone(),
                        location: updated.location.clone(),
                        create_teams_meeting: draft.meeting_link == MeetingLinkChoice::TeamsMeeting,
                    };
                    match write_outlook_event_to_source(src, &*self.secrets, &o_write) {
                        Ok(res) => {
                            updated.remote_href = Some(res.remote_href);
                            if let Some(join_url) = res.teams_join_url
                                && !updated.meeting_links.iter().any(|l| l.url == join_url)
                            {
                                updated.meeting_links.push(MeetingLink {
                                    platform: MeetingPlatform::Teams,
                                    url: join_url,
                                });
                            }
                        }
                        Err(msg) => {
                            self.last_sync_errors.push(SourceSyncError {
                                source_id: src.id.clone(),
                                source_name: src.name.clone(),
                                message: msg,
                            });
                        }
                    }
                }
                break;
            }
        }

        self.store.upsert_unified_event(&updated)?;
        self.refresh_from_store()?;
        Ok(updated)
    }

    pub fn rsvp_selected_event(&mut self, status: RsvpStatus) -> Result<(), StoreError> {
        let mut selected = self
            .selected_event()
            .cloned()
            .ok_or_else(|| StoreError::new("no event selected"))?;

        if selected.read_only {
            return Err(StoreError::new(
                "Event is read-only and does not support RSVP",
            ));
        }

        selected.rsvp_status = Some(status);
        let uid = selected.ical_uid.clone().unwrap_or_else(|| selected.id.clone());

        for src_id in &selected.source_ids {
            if let Some(src) = self.config.calendar_sources.iter().find(|s| &s.id == src_id)
                && src.writable
                && !src.url.is_empty()
            {
                let attendee = src.username.as_deref().unwrap_or("user@xbabel.local");
                if let Err(msg) = rsvp_on_source(
                    src,
                    &*self.secrets,
                    &uid,
                    &selected.title,
                    selected.start_epoch_secs,
                    selected.end_epoch_secs,
                    attendee,
                    status,
                    selected.remote_href.as_deref(),
                ) {
                    self.last_sync_errors.push(SourceSyncError {
                        source_id: src.id.clone(),
                        source_name: src.name.clone(),
                        message: msg,
                    });
                }
                break;
            }
        }

        self.store.upsert_unified_event(&selected)?;
        self.refresh_from_store()?;
        Ok(())
    }

    fn resolve_write_targets(&self, extra_ids: &[String]) -> Vec<CalendarSourceConfig> {
        let preferred_default = match self.context_filter {
            ContextFilter::Work => self.config.work_default_calendar_id.as_deref(),
            ContextFilter::Personal => self.config.personal_default_calendar_id.as_deref(),
            ContextFilter::All => self
                .config
                .work_default_calendar_id
                .as_deref()
                .or(self.config.personal_default_calendar_id.as_deref()),
        };

        let mut selected: Vec<CalendarSourceConfig> = Vec::new();
        if let Some(default_id) = preferred_default
            && let Some(src) = self
                .config
                .calendar_sources
                .iter()
                .find(|s| s.id == default_id && s.enabled && s.writable)
        {
            selected.push(src.clone());
        } else if let Some(first_writable) = self
            .config
            .calendar_sources
            .iter()
            .find(|s| s.enabled && s.writable && self.context_filter.matches(s.context))
        {
            selected.push(first_writable.clone());
        }

        for extra_id in extra_ids {
            if let Some(src) = self
                .config
                .calendar_sources
                .iter()
                .find(|s| &s.id == extra_id && s.enabled && s.writable)
                && !selected.iter().any(|existing| existing.id == src.id)
            {
                selected.push(src.clone());
            }
        }

        selected
    }

    pub fn visible_events(&self) -> Vec<&UnifiedEvent> {
        let account_contexts = self.account_context_map();
        let disabled_sources = self.disabled_source_set();
        let known_sources = self.known_source_set();

        self.cached_events
            .iter()
            .filter(|ev| {
                self.event_visible_with_lookup(
                    ev,
                    &account_contexts,
                    &disabled_sources,
                    &known_sources,
                )
            })
            .collect()
    }

    fn account_context_map(&self) -> HashMap<&AccountId, ContextKind> {
        self.config
            .accounts
            .iter()
            .map(|acc| (&acc.id, acc.context))
            .collect()
    }

    fn disabled_source_set(&self) -> HashSet<&str> {
        self.config
            .calendar_sources
            .iter()
            .filter(|s| !s.enabled)
            .map(|s| s.id.as_str())
            .collect()
    }

    fn known_source_set(&self) -> HashSet<&str> {
        self.config
            .calendar_sources
            .iter()
            .map(|s| s.id.as_str())
            .collect()
    }

    fn event_visible_with_lookup(
        &self,
        ev: &UnifiedEvent,
        account_contexts: &HashMap<&AccountId, ContextKind>,
        disabled_sources: &HashSet<&str>,
        known_sources: &HashSet<&str>,
    ) -> bool {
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

    pub fn add_google_calendar_sources(
        &mut self,
        display_name: String,
        email: Option<String>,
        context: ContextKind,
        secret: &GoogleOAuthSecret,
        api_base: &str,
        discovered: Vec<GoogleCalendarInfo>,
    ) -> Result<Vec<CalendarSourceConfig>, StoreError> {
        let idx = self.config.accounts.len() + 1;
        let account_id = AccountId(format!("google-{idx}"));
        let secret_key = google_secret_key(&account_id);
        let serialized_secret = serde_json::to_string(secret)
            .map_err(|err| StoreError::new(format!("serialize google secret failed: {err}")))?;
        self.secrets.set_secret(&secret_key, &serialized_secret)?;

        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name,
            provider: ProviderKind::ExternalPlugin("google-calendar".into()),
            context,
        });

        let mut added = Vec::new();
        for cal in discovered {
            let src_idx = self.config.calendar_sources.len() + 1;
            let cfg = CalendarSourceConfig {
                id: format!("src-google-{src_idx}"),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::GoogleCalendar,
                context,
                name: cal.summary,
                color_hex: cal
                    .background_color
                    .unwrap_or_else(|| String::from("#4285F4")),
                enabled: true,
                writable: cal.writable,
                url: google_calendar_source_url(api_base, &cal.id),
                username: email.clone(),
            };
            self.config.calendar_sources.push(cfg.clone());
            added.push(cfg);
        }
        self.persist_config()?;
        Ok(added)
    }

    pub fn add_teams_account(
        &mut self,
        display_name: &str,
        kind: TeamsAccountKind,
        context: ContextKind,
    ) -> Result<TeamsSessionSpec, StoreError> {
        let idx = self.config.accounts.len() + 1;
        let slug = match kind {
            TeamsAccountKind::Org => "org",
            TeamsAccountKind::Personal => "personal",
        };
        let account_id = AccountId(format!("teams:{slug}:{idx}"));
        let partition_name = stage_partition_name(&account_id, context);
        let spec = TeamsSessionSpec {
            account_id: account_id.clone(),
            context,
            kind,
            partition_name,
        };

        self.config.accounts.push(AccountConfig {
            id: account_id.clone(),
            display_name: display_name.to_string(),
            provider: spec.provider_kind(),
            context,
        });

        let src_idx = self.config.calendar_sources.len() + 1;
        self.config.calendar_sources.push(CalendarSourceConfig {
            id: format!("src-teams-{src_idx}"),
            account_id,
            kind: CalendarSourceKind::OutlookTeams,
            context,
            name: format!("{display_name} Kalender"),
            color_hex: String::from("#60A5FA"),
            enabled: true,
            writable: true,
            url: outlook_calendar_source_url(OUTLOOK_GRAPH_API_BASE, "primary"),
            username: None,
        });
        self.persist_config()?;
        Ok(spec)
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

    pub fn set_default_jitsi_base_url(&mut self, base_url: &str) -> Result<(), StoreError> {
        let trimmed = base_url.trim().trim_end_matches('/');
        if trimmed.is_empty() {
            return Err(StoreError::new("Jitsi Basis-URL darf nicht leer sein"));
        }
        self.config.default_jitsi_base_url = trimmed.to_string();
        self.persist_config()
    }

    pub fn set_context_default_calendar(
        &mut self,
        context: ContextKind,
        source_id: Option<String>,
    ) -> Result<(), StoreError> {
        match context {
            ContextKind::Work => self.config.work_default_calendar_id = source_id,
            ContextKind::Personal => self.config.personal_default_calendar_id = source_id,
        }
        self.persist_config()
    }

    pub fn set_quiet_hours(&mut self, context: ContextKind, enabled: bool) -> Result<(), StoreError> {
        match context {
            ContextKind::Work => self.config.work_quiet_hours.enabled = enabled,
            ContextKind::Personal => self.config.personal_quiet_hours.enabled = enabled,
        }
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

    pub fn active_stage(&self) -> Option<&ActiveStageInfo> {
        self.active_stage.as_ref()
    }

    pub fn join_event_meeting(
        &mut self,
        event_id: &str,
        now_epoch_secs: i64,
    ) -> Result<&ActiveStageInfo, ProviderError> {
        let event = self
            .cached_events
            .iter()
            .find(|ev| ev.id == event_id)
            .cloned()
            .ok_or_else(|| ProviderError::new(format!("Termin '{event_id}' nicht gefunden")))?;
        let link = event
            .meeting_links
            .first()
            .cloned()
            .ok_or_else(|| ProviderError::new("Termin enthält keinen erkannten Meeting-Link"))?;
        let context = self.resolve_event_context(&event);
        let account_id = self.resolve_stage_account(&event, link.platform, context);

        self.stage
            .open_stage_in_context(&account_id, context, &link)?;
        self.reminders.dismiss(&event.id);
        self.pending_reminders.retain(|rem| rem.event_id != event.id);

        self.active_stage = Some(ActiveStageInfo {
            event_id: event.id,
            title: event.title,
            account_id,
            context,
            link,
            started_epoch_secs: now_epoch_secs,
            muted: false,
        });
        Ok(self.active_stage.as_ref().expect("just set"))
    }

    pub fn toggle_stage_mute(&mut self) -> Result<String, ProviderError> {
        let status = self.stage.toggle_mute()?;
        if let Some(stage) = self.active_stage.as_mut() {
            stage.muted = !stage.muted;
        }
        Ok(status)
    }

    pub fn leave_stage(&mut self) -> Result<(), ProviderError> {
        self.stage.close_stage()?;
        self.active_stage = None;
        Ok(())
    }

    pub fn poll_reminders(&mut self, now_epoch_secs: i64, local_hour: u8) -> Vec<DueReminder> {
        let with_context: Vec<(UnifiedEvent, ContextKind)> = self
            .cached_events
            .iter()
            .map(|ev| (ev.clone(), self.resolve_event_context(ev)))
            .collect();
        let work_quiet = QuietHoursWindow {
            enabled: self.config.work_quiet_hours.enabled,
            active_start_hour: self.config.work_quiet_hours.active_start_hour,
            active_end_hour: self.config.work_quiet_hours.active_end_hour,
        };
        let personal_quiet = QuietHoursWindow {
            enabled: self.config.personal_quiet_hours.enabled,
            active_start_hour: self.config.personal_quiet_hours.active_start_hour,
            active_end_hour: self.config.personal_quiet_hours.active_end_hour,
        };
        let due = self.reminders.poll_with_quiet_hours(
            &with_context,
            now_epoch_secs,
            local_hour,
            work_quiet,
            personal_quiet,
        );
        self.pending_reminders.retain(|rem| {
            let until = rem.start_epoch_secs - now_epoch_secs;
            until >= -60
        });
        for item in &due {
            if !self
                .pending_reminders
                .iter()
                .any(|existing| existing.event_id == item.event_id)
            {
                self.pending_reminders.push(item.clone());
            }
        }
        due
    }

    pub fn active_reminder(&self) -> Option<&DueReminder> {
        self.pending_reminders.first()
    }

    pub fn dismiss_reminder(&mut self, event_id: &str) {
        self.reminders.dismiss(event_id);
        self.pending_reminders.retain(|rem| rem.event_id != event_id);
    }

    fn resolve_event_context(&self, event: &UnifiedEvent) -> ContextKind {
        for acc_id in &event.source_accounts {
            if let Some(acc) = self.config.accounts.iter().find(|a| &a.id == acc_id) {
                return acc.context;
            }
        }
        for src_id in &event.source_ids {
            if let Some(src) = self.config.calendar_sources.iter().find(|s| &s.id == src_id) {
                return src.context;
            }
        }
        ContextKind::Personal
    }

    fn resolve_stage_account(
        &self,
        event: &UnifiedEvent,
        platform: MeetingPlatform,
        context: ContextKind,
    ) -> AccountId {
        if platform == MeetingPlatform::Teams {
            let preferred_provider = match context {
                ContextKind::Work => ProviderKind::TeamsOrg,
                ContextKind::Personal => ProviderKind::TeamsPersonal,
            };
            if let Some(acc) = self
                .config
                .accounts
                .iter()
                .find(|a| a.provider == preferred_provider)
            {
                return acc.id.clone();
            }
        }
        event.source_accounts.first().cloned().unwrap_or_else(|| {
            AccountId(match context {
                ContextKind::Work => String::from("stage:work"),
                ContextKind::Personal => String::from("stage:personal"),
            })
        })
    }

    pub fn search_palette(&self, query: &str) -> Result<Vec<PaletteItem>, StoreError> {
        let trimmed = query.trim();
        let needle = trimmed.to_lowercase();

        let catalog: [(&'static str, &'static str, &'static str, &'static str, QuickCommand); 7] = [
            (
                "cmd-new-event",
                "Neuer Termin",
                "Kalender · New Event",
                "neuer termin new event create erstellen",
                QuickCommand::NewEvent,
            ),
            (
                "cmd-join-next",
                "Nächstes Meeting beitreten",
                "Smart-Join · Join Next",
                "naechstes nächstes meeting join beitreten call stage",
                QuickCommand::JoinNextMeeting,
            ),
            (
                "cmd-sync-now",
                "Kalender jetzt syncen",
                "Sync Now",
                "sync aktualisieren refresh kalender",
                QuickCommand::SyncNow,
            ),
            (
                "cmd-jump-today",
                "Heute anzeigen",
                "Navigation · Jump Today",
                "heute today jump",
                QuickCommand::JumpToday,
            ),
            (
                "cmd-ctx-all",
                "Kontext: Alle",
                "Switch Context",
                "kontext context alle all switch",
                QuickCommand::SwitchContext(ContextFilter::All),
            ),
            (
                "cmd-ctx-work",
                "Kontext: Arbeit",
                "Switch Context",
                "kontext context arbeit work switch",
                QuickCommand::SwitchContext(ContextFilter::Work),
            ),
            (
                "cmd-ctx-personal",
                "Kontext: Privat",
                "Switch Context",
                "kontext context privat personal switch",
                QuickCommand::SwitchContext(ContextFilter::Personal),
            ),
        ];

        let mut command_items: Vec<PaletteItem> = catalog
            .into_iter()
            .filter(|(_, label, hint, keywords, _)| {
                needle.is_empty()
                    || label.to_lowercase().contains(&needle)
                    || hint.to_lowercase().contains(&needle)
                    || keywords.contains(&needle)
            })
            .map(|(id, label, hint, _, action)| PaletteItem::Command {
                id,
                label,
                hint,
                action,
            })
            .collect();

        let account_contexts = self.account_context_map();
        let disabled_sources = self.disabled_source_set();
        let known_sources = self.known_source_set();

        let mut event_candidates: Vec<UnifiedEvent> = if trimmed.is_empty() {
            let now_secs = Utc::now().timestamp();
            let mut upcoming: Vec<UnifiedEvent> = self
                .cached_events
                .iter()
                .filter(|ev| ev.end_epoch_secs >= now_secs)
                .filter(|ev| {
                    self.event_visible_with_lookup(
                        ev,
                        &account_contexts,
                        &disabled_sources,
                        &known_sources,
                    )
                })
                .cloned()
                .collect();
            upcoming.sort_by_key(|ev| ev.start_epoch_secs);
            if upcoming.is_empty() {
                upcoming = self
                    .cached_events
                    .iter()
                    .filter(|ev| {
                        self.event_visible_with_lookup(
                            ev,
                            &account_contexts,
                            &disabled_sources,
                            &known_sources,
                        )
                    })
                    .cloned()
                    .collect();
                upcoming.sort_by_key(|ev| std::cmp::Reverse(ev.start_epoch_secs));
            }
            upcoming.truncate(6);
            upcoming
        } else {
            let mut hits: Vec<UnifiedEvent> = self
                .store
                .search_events(trimmed)?
                .into_iter()
                .filter(|ev| {
                    self.event_visible_with_lookup(
                        ev,
                        &account_contexts,
                        &disabled_sources,
                        &known_sources,
                    )
                })
                .collect();
            hits.sort_by_key(|ev| {
                let lower = ev.title.to_lowercase();
                let rank = if lower == needle {
                    0u8
                } else if lower.starts_with(&needle) {
                    1u8
                } else {
                    2u8
                };
                (rank, ev.start_epoch_secs)
            });
            hits.truncate(12);
            hits
        };

        let mut results = Vec::new();
        if trimmed.is_empty() {
            results.append(&mut command_items);
            for ev in event_candidates.drain(..) {
                results.push(event_to_palette_item(&ev));
            }
        } else {
            for ev in event_candidates.drain(..) {
                results.push(event_to_palette_item(&ev));
            }
            results.append(&mut command_items);
        }
        Ok(results)
    }

    pub fn execute_palette_item(
        &mut self,
        item: &PaletteItem,
        now_epoch_secs: i64,
    ) -> Result<PaletteOutcome, ProviderError> {
        match item {
            PaletteItem::Event { event_id, .. } => {
                let ev = self
                    .visible_events()
                    .into_iter()
                    .find(|ev| &ev.id == event_id)
                    .cloned()
                    .ok_or_else(|| {
                        ProviderError::new(format!("Termin '{event_id}' nicht sichtbar"))
                    })?;
                if let Some(date) = event_local_date(&ev) {
                    self.anchor_date = date;
                }
                self.section = HubSection::Calendar;
                self.select_event(event_id);
                Ok(PaletteOutcome::JumpedToEvent(event_id.clone()))
            }
            PaletteItem::Command { action, .. } => match action {
                QuickCommand::NewEvent => {
                    self.section = HubSection::Calendar;
                    Ok(PaletteOutcome::OpenNewEventEditor)
                }
                QuickCommand::SyncNow => Ok(PaletteOutcome::TriggerSync),
                QuickCommand::JumpToday => {
                    self.section = HubSection::Calendar;
                    self.jump_today();
                    Ok(PaletteOutcome::JumpedToday)
                }
                QuickCommand::SwitchContext(filter) => {
                    self.set_context_filter(*filter);
                    Ok(PaletteOutcome::SwitchedContext(*filter))
                }
                QuickCommand::JoinNextMeeting => {
                    let mut upcoming: Vec<UnifiedEvent> = self
                        .visible_events()
                        .into_iter()
                        .filter(|ev| ev.end_epoch_secs >= now_epoch_secs && !ev.meeting_links.is_empty())
                        .cloned()
                        .collect();
                    upcoming.sort_by_key(|ev| ev.start_epoch_secs);
                    let Some(next) = upcoming.into_iter().next() else {
                        return Ok(PaletteOutcome::NoNextMeeting);
                    };
                    if let Some(date) = event_local_date(&next) {
                        self.anchor_date = date;
                    }
                    self.section = HubSection::Calendar;
                    self.select_event(&next.id);
                    self.join_event_meeting(&next.id, now_epoch_secs)?;
                    Ok(PaletteOutcome::JoinedMeeting(next.id))
                }
            },
        }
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
        .map(|dt| dt.with_timezone(&Local).format("%d.%m.%Y %H:%M").to_string())
        .unwrap_or_else(|| ev.start_epoch_secs.to_string());
    let end = DateTime::from_timestamp(ev.end_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_else(|| ev.end_epoch_secs.to_string());
    format!("{start}–{end}")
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

    #[test]
    fn navigates_anchor_date_and_filters_events_per_view() {
        use chrono::{NaiveDate, TimeZone, Utc};

        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let day1 = Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0).unwrap().timestamp();
        let day5 = Utc.with_ymd_and_hms(2026, 12, 5, 11, 0, 0).unwrap().timestamp();
        let next_month = Utc.with_ymd_and_hms(2027, 1, 10, 14, 0, 0).unwrap().timestamp();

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
        assert_eq!(hub.anchor_date(), NaiveDate::from_ymd_opt(2027, 1, 1).unwrap());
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

        let start = Utc.with_ymd_and_hms(2026, 12, 2, 10, 0, 0).unwrap().timestamp();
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
        assert!(empty_hits.iter().any(|i| matches!(i, PaletteItem::Command { .. })));
        assert!(empty_hits.iter().any(|i| matches!(i, PaletteItem::Event { .. })));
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
        assert_eq!(hub.selected_event().map(|e| e.id.as_str()), Some("ev-target"));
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
        let start = Utc.with_ymd_and_hms(2026, 12, 4, 15, 0, 0).unwrap().timestamp();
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
}
