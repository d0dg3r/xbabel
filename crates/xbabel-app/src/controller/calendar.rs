use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarMiniMonth {
    pub year: i32,
    pub month: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarStageSource {
    pub id: String,
    pub name: String,
    pub color_hex: String,
    /// Off when the left column hides this source from the calendar views.
    pub shown: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarStageEvent {
    pub id: String,
    pub color_hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarStageDay {
    pub date: NaiveDate,
    pub events: Vec<CalendarStageEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarStage {
    pub mini_month: CalendarMiniMonth,
    pub sources: Vec<CalendarStageSource>,
    pub days: Vec<CalendarStageDay>,
}

impl HubController {
    pub fn calendar_view(&self) -> CalendarView {
        self.calendar_view
    }
    pub fn set_calendar_view(&mut self, view: CalendarView) {
        if self.calendar_view != view {
            self.time_grid_opening += 1;
        }
        self.calendar_view = view;
    }
    /// Which opening of the time grid is current. Paging keeps it, so the shell keeps the
    /// scroll position; a new value tells the shell to scroll to the opening offset again.
    /// Session only: nothing about it reaches the store.
    pub fn time_grid_opening(&self) -> u64 {
        self.time_grid_opening
    }
    pub fn anchor_date(&self) -> NaiveDate {
        self.anchor_date
    }
    pub fn set_anchor_date(&mut self, date: NaiveDate) {
        self.anchor_date = date;
    }
    /// «+N more» in a month cell: that day, in the day view. The same calls as the view
    /// switch and the date navigation, so the time grid opens fresh.
    pub fn open_day_from_month(&mut self, date: NaiveDate) {
        self.set_anchor_date(date);
        self.set_calendar_view(CalendarView::Day);
    }
    pub fn step_period(&mut self, delta: i32) {
        self.anchor_date = match self.calendar_view {
            CalendarView::Day | CalendarView::Agenda => {
                self.anchor_date + Duration::days(i64::from(delta))
            }
            CalendarView::Week => self.anchor_date + Duration::days(i64::from(delta) * 7),
            CalendarView::Month => {
                let first =
                    NaiveDate::from_ymd_opt(self.anchor_date.year(), self.anchor_date.month(), 1)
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
    pub fn jump_today(&mut self, now: DateTime<Local>) {
        self.anchor_date = now.date_naive();
        self.time_grid_opening += 1;
    }
    pub fn events_for_active_view(&self) -> Vec<&UnifiedEvent> {
        let visible = self.calendar_events();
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
                let start =
                    NaiveDate::from_ymd_opt(self.anchor_date.year(), self.anchor_date.month(), 1)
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
    /// Creates the **UnifiedEvent** in `target` when given, else in the default
    /// **CalendarSource** of the active **Context**, plus the draft's extra calendars.
    pub(super) fn create_event_into(
        &mut self,
        draft: EventDraft,
        target: Option<&str>,
    ) -> Result<UnifiedEvent, StoreError> {
        let targets = self.resolve_write_targets(target, &draft.extra_target_source_ids);
        let source_ids: Vec<String> = targets.iter().map(|s| s.id.clone()).collect();
        let mut source_accounts: Vec<AccountId> = Vec::new();
        for src in &targets {
            if !source_accounts.contains(&src.account_id) {
                source_accounts.push(src.account_id.clone());
            }
        }

        let stamp = Utc::now()
            .timestamp_nanos_opt()
            .unwrap_or(draft.start_epoch_secs);
        let uid = format!(
            "xbabel-{}{}",
            stamp.abs(),
            super::calendar_sync_removals::HUB_EVENT_UID_DOMAIN
        );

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
                    let platform =
                        detect_meeting_platform(&trimmed).unwrap_or(MeetingPlatform::Jitsi);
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
                    recurrence_id_epoch_secs: None,
                };
                match write_event_to_source(src, &self.secrets, &write) {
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
                match write_google_event_to_source(src, &self.secrets, &g_write) {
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
                match write_outlook_event_to_source(src, &self.secrets, &o_write) {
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
            organizer_address: None,
            attendee_addresses: Vec::new(),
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
        let missing = self.settings_event_missing(event_id);
        let existing = self
            .cached_events
            .iter()
            .find(|e| e.id == event_id)
            .cloned()
            .ok_or_else(|| StoreError::new(missing))?;

        if existing.read_only {
            return Err(StoreError::new(self.settings_event_readonly()));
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
                let stamp = Utc::now()
                    .timestamp_nanos_opt()
                    .unwrap_or(draft.start_epoch_secs);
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
                    let platform =
                        detect_meeting_platform(&trimmed).unwrap_or(MeetingPlatform::Jitsi);
                    updated.meeting_links = vec![MeetingLink {
                        platform,
                        url: trimmed,
                    }];
                }
            }
        }

        let want_meet = draft.meeting_link == MeetingLinkChoice::GoogleMeet;
        let raw_uid = updated
            .ical_uid
            .clone()
            .unwrap_or_else(|| updated.id.clone());
        let (uid, recurrence_id) = split_series_occurrence(&raw_uid);
        let target_src_ids = updated.source_ids.clone();
        for src_id in &target_src_ids {
            if let Some(src) = self
                .config
                .calendar_sources
                .iter()
                .find(|s| &s.id == src_id)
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
                        rrule: if recurrence_id.is_some() {
                            None
                        } else {
                            draft.repeat.to_rrule().map(ToString::to_string)
                        },
                        recurrence_id_epoch_secs: recurrence_id,
                    };
                    if let Err(msg) = write_event_to_source(src, &self.secrets, &write) {
                        self.last_sync_errors.push(SourceSyncError {
                            source_id: src.id.clone(),
                            source_name: src.name.clone(),
                            message: msg,
                        });
                    }
                } else if src.kind == CalendarSourceKind::GoogleCalendar {
                    let event_id = updated.remote_href.as_deref().and_then(|href| {
                        href.rsplit_once("/events/").map(|(_, id)| id.to_string())
                    });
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
                    match write_google_event_to_source(src, &self.secrets, &g_write) {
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
                    let event_id = updated.remote_href.as_deref().and_then(|href| {
                        href.rsplit_once("/events/").map(|(_, id)| id.to_string())
                    });
                    let o_write = OutlookEventWrite {
                        event_id,
                        title: updated.title.clone(),
                        start_epoch_secs: updated.start_epoch_secs,
                        end_epoch_secs: updated.end_epoch_secs,
                        description: updated.description.clone(),
                        location: updated.location.clone(),
                        create_teams_meeting: draft.meeting_link == MeetingLinkChoice::TeamsMeeting,
                    };
                    match write_outlook_event_to_source(src, &self.secrets, &o_write) {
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
    /// Accept, Maybe or Decline on the selected event. Sends nothing: hands back the answer for
    /// the shell to run in the background (`run_event_answer`, then `apply_event_answer`). An
    /// event without a writable **CalendarSource** takes the answer at once (`None`).
    pub fn rsvp_selected_event(
        &mut self,
        status: RsvpStatus,
    ) -> Result<Option<EventAnswer>, StoreError> {
        let mut selected = self
            .selected_event()
            .cloned()
            .ok_or_else(|| StoreError::new("no event selected"))?;

        if selected.read_only {
            return Err(StoreError::new(
                "Event is read-only and does not support RSVP",
            ));
        }
        if let Some(copy) = self.invitation_copy(&selected) {
            self.pending_answers.insert(selected.id.clone(), status);
            return Ok(Some(self.invitation_answer(&selected, copy, status)));
        }

        let uid = selected
            .ical_uid
            .clone()
            .unwrap_or_else(|| selected.id.clone());
        let writable = selected.source_ids.iter().find_map(|src_id| {
            self.config
                .calendar_sources
                .iter()
                .find(|s| &s.id == src_id && s.writable && !s.url.is_empty())
        });
        if let Some(src) = writable {
            let src = src.clone();
            self.pending_answers.insert(selected.id.clone(), status);
            return Ok(Some(EventAnswer {
                event_id: selected.id.clone(),
                status,
                calendar: src.clone(),
                uid,
                href: selected.remote_href.clone(),
                write: event_answer::AnswerWrite::Rsvp {
                    attendee: src
                        .username
                        .clone()
                        .unwrap_or_else(|| "user@xbabel.local".to_string()),
                },
            }));
        }

        selected.rsvp_status = Some(status);
        self.store.upsert_unified_event(&selected)?;
        self.refresh_from_store()?;
        Ok(None)
    }
    pub(super) fn resolve_write_targets(
        &self,
        target: Option<&str>,
        extra_ids: &[String],
    ) -> Vec<CalendarSourceConfig> {
        let preferred_default = target.or(match self.context_filter {
            ContextFilter::Work => self.config.work_default_calendar_id.as_deref(),
            ContextFilter::Personal => self.config.personal_default_calendar_id.as_deref(),
            ContextFilter::All => self
                .config
                .work_default_calendar_id
                .as_deref()
                .or(self.config.personal_default_calendar_id.as_deref()),
        });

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
}

fn event_on_civil_day(event: &UnifiedEvent, day: NaiveDate, zone: chrono_tz::Tz) -> bool {
    if let Some(day_str) = &event.all_day_date
        && let Ok(start_d) = NaiveDate::parse_from_str(day_str, "%Y-%m-%d")
    {
        let end_d = event
            .all_day_end_date
            .as_deref()
            .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
            .unwrap_or_else(|| start_d + Duration::days(1));
        return day >= start_d && day < end_d;
    }
    let Some(start) = DateTime::from_timestamp(event.start_epoch_secs, 0) else {
        return false;
    };
    let start_day = start.with_timezone(&zone).date_naive();
    let end_day = DateTime::from_timestamp(event.end_epoch_secs.max(event.start_epoch_secs), 0)
        .map(|instant| instant.with_timezone(&zone).date_naive())
        .unwrap_or(start_day);
    day >= start_day && day <= end_day
}

impl HubController {
    /// The **UnifiedEvent**s of the active **Context** whose source is on in **Settings**.
    /// **Today**, the palette and the **Call** Cockpit read these; the calendar views read
    /// [`Self::calendar_events`].
    pub fn visible_events(&self) -> Vec<&UnifiedEvent> {
        let account_contexts = self.account_context_map();
        let out_of_view_sources = self.out_of_view_source_set();
        let known_sources = self.known_source_set();

        self.cached_events
            .iter()
            .filter(|ev| {
                self.event_visible_with_lookup(
                    ev,
                    &account_contexts,
                    &out_of_view_sources,
                    &known_sources,
                )
            })
            .collect()
    }
    pub(crate) fn account_context_map(&self) -> HashMap<&AccountId, ContextKind> {
        self.config
            .accounts
            .iter()
            .map(|acc| (&acc.id, acc.context))
            .collect()
    }
    /// [`Self::visible_events`] without the sources hidden in the calendar's left column:
    /// what day, week, month and agenda show.
    pub fn calendar_events(&self) -> Vec<&UnifiedEvent> {
        let switched_off = self.out_of_view_source_set();
        self.visible_events()
            .into_iter()
            .filter(|ev| {
                ev.source_ids.is_empty()
                    || ev.source_ids.iter().any(|id| {
                        !self.hidden_calendar_sources.contains(id)
                            && !switched_off.contains(id.as_str())
                    })
            })
            .collect()
    }
    /// Sources whose events stay out of view everywhere: disabled in **Settings**.
    pub(crate) fn out_of_view_source_set(&self) -> HashSet<&str> {
        self.config
            .calendar_sources
            .iter()
            .filter(|s| !s.enabled)
            .map(|s| s.id.as_str())
            .collect()
    }
    /// The left column's toggle: hides a **CalendarSource** from day, week, month and agenda,
    /// or shows it again. Session state only; the source keeps syncing.
    pub fn toggle_calendar_source_shown(&mut self, source_id: &str) {
        if !self.hidden_calendar_sources.remove(source_id) {
            self.hidden_calendar_sources.insert(source_id.to_string());
        }
        let selected_shown = self
            .selected_event_id
            .as_deref()
            .is_some_and(|id| self.calendar_events().iter().any(|ev| ev.id == id));
        if !selected_shown {
            self.selected_event_id = None;
        }
    }
    pub(crate) fn known_source_set(&self) -> HashSet<&str> {
        self.config
            .calendar_sources
            .iter()
            .map(|s| s.id.as_str())
            .collect()
    }
    pub(crate) fn event_visible_with_lookup(
        &self,
        ev: &UnifiedEvent,
        account_contexts: &HashMap<&AccountId, ContextKind>,
        out_of_view_sources: &HashSet<&str>,
        known_sources: &HashSet<&str>,
    ) -> bool {
        if !ev.source_ids.is_empty()
            && ev
                .source_ids
                .iter()
                .all(|id| known_sources.contains(id.as_str()))
            && ev
                .source_ids
                .iter()
                .all(|id| out_of_view_sources.contains(id.as_str()))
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
    /// Mini-month, CalendarSource list, and a seven-day grid in the Hub time zone.
    pub fn calendar_stage(&self) -> CalendarStage {
        let zone = self.hub_tz();
        let week_start = self.anchor_date.week(Weekday::Mon).first_day();
        let days = (0..7)
            .map(|offset| {
                let date = week_start + Duration::days(offset);
                let events = self
                    .calendar_events()
                    .into_iter()
                    .filter(|event| event_on_civil_day(event, date, zone))
                    .map(|event| CalendarStageEvent {
                        id: event.id.clone(),
                        color_hex: self.source_color_hex(event),
                    })
                    .collect();
                CalendarStageDay { date, events }
            })
            .collect();
        CalendarStage {
            mini_month: CalendarMiniMonth {
                year: self.anchor_date.year(),
                month: self.anchor_date.month(),
            },
            sources: self
                .config
                .calendar_sources
                .iter()
                .filter(|source| source.enabled && self.context_filter.matches(source.context))
                .map(|source| CalendarStageSource {
                    id: source.id.clone(),
                    name: source.name.clone(),
                    color_hex: source.color_hex.clone(),
                    shown: !self.hidden_calendar_sources.contains(&source.id),
                })
                .collect(),
            days,
        }
    }

    fn source_color_hex(&self, event: &UnifiedEvent) -> String {
        event
            .source_ids
            .first()
            .and_then(|source_id| {
                self.config
                    .calendar_sources
                    .iter()
                    .find(|source| source.id == *source_id)
            })
            .map(|source| source.color_hex.clone())
            .unwrap_or_default()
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
}

impl HubController {
    /// Tooltip for one Calendar period step, in the active **InterfaceLanguage**.
    pub fn calendar_step_label(&self, step: crate::surface::CalendarStep) -> &'static str {
        use crate::surface::CalendarStep;
        match (self.interface_language, step) {
            (InterfaceLanguage::German, CalendarStep::Previous) => "Zurück",
            (InterfaceLanguage::German, CalendarStep::Next) => "Weiter",
            (InterfaceLanguage::English, CalendarStep::Previous) => "Previous",
            (InterfaceLanguage::English, CalendarStep::Next) => "Next",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    /// 2026-06-15 02:30 UTC is 2026-06-14 22:30 in America/New_York (EDT).
    const NEW_YORK_EDGE_EPOCH: i64 = 1_781_490_600;
    /// 2026-06-14 23:30 UTC is 2026-06-15 01:30 in Europe/Zurich (CEST).
    const ZURICH_EDGE_EPOCH: i64 = 1_781_479_800;

    #[test]
    fn calendar_step_labels_follow_the_interface_language() {
        use crate::surface::CalendarStep;

        let mut hub = hub_with_zone("Europe/Zurich");
        assert_eq!(hub.calendar_step_label(CalendarStep::Previous), "Zurück");
        assert_eq!(hub.calendar_step_label(CalendarStep::Next), "Weiter");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(hub.calendar_step_label(CalendarStep::Previous), "Previous");
        assert_eq!(hub.calendar_step_label(CalendarStep::Next), "Next");
    }

    #[test]
    fn calendar_stage_reports_mini_month_sources_and_a_seven_day_grid_in_the_hub_zone() {
        let mut new_york = hub_with_zone("America/New_York");
        new_york.set_anchor_date(NaiveDate::from_ymd_opt(2026, 6, 14).expect("anchor"));
        new_york.cached_events.push(edge_event(
            "late-in-new-york",
            NEW_YORK_EDGE_EPOCH,
            "src-work",
        ));
        let stage = new_york.calendar_stage();
        assert_eq!(
            stage.mini_month,
            CalendarMiniMonth {
                year: 2026,
                month: 6
            }
        );
        assert_eq!(
            stage.sources,
            vec![CalendarStageSource {
                id: "src-work".into(),
                name: "Arbeit".into(),
                color_hex: "#2DD4BF".into(),
                shown: true,
            }]
        );
        assert_eq!(
            stage.days.iter().map(|day| day.date).collect::<Vec<_>>(),
            (0..7)
                .map(|offset| {
                    NaiveDate::from_ymd_opt(2026, 6, 8).expect("monday") + Duration::days(offset)
                })
                .collect::<Vec<_>>()
        );
        let sunday = stage
            .days
            .iter()
            .find(|day| day.date == NaiveDate::from_ymd_opt(2026, 6, 14).expect("sunday"))
            .expect("sunday column");
        assert_eq!(
            sunday.events,
            vec![CalendarStageEvent {
                id: "late-in-new-york".into(),
                color_hex: "#2DD4BF".into(),
            }]
        );
        assert!(
            stage
                .days
                .iter()
                .filter(|day| day.date != NaiveDate::from_ymd_opt(2026, 6, 14).expect("sunday"))
                .all(|day| day.events.is_empty())
        );

        let os_name = operating_system_zone_name();
        let os_day = match os_name.as_str() {
            "Europe/Zurich" => NaiveDate::from_ymd_opt(2026, 6, 15).expect("zurich day"),
            other => panic!("worked example missing for operating system zone {other}"),
        };
        let mut os_zone = hub_with_zone("");
        os_zone.set_anchor_date(os_day);
        os_zone.cached_events.push(edge_event(
            "after-midnight-here",
            ZURICH_EDGE_EPOCH,
            "src-work",
        ));
        let stage = os_zone.calendar_stage();
        assert_eq!(os_zone.hub_time_zone(), os_name);
        let placed: Vec<_> = stage
            .days
            .iter()
            .filter(|day| {
                day.events
                    .iter()
                    .any(|event| event.id == "after-midnight-here")
            })
            .map(|day| day.date)
            .collect();
        assert_eq!(placed, vec![os_day]);
        assert_eq!(
            stage
                .days
                .iter()
                .find(|day| day.date == os_day)
                .expect("os day")
                .events[0]
                .color_hex,
            "#2DD4BF"
        );
    }

    #[test]
    fn opening_the_calendar_leaves_the_meeting_stage_and_the_chats_message() {
        let mut hub = hub_with_zone("Europe/Zurich");
        hub.open_thread = Some(OpenThread {
            conversation_id: "19:ada".into(),
            lines: vec![
                ChatLine::plain("1", "See this"),
                ChatLine {
                    root_id: None,
                    links: Vec::new(),
                    id: "2".into(),
                    body: "fn main() {}".into(),
                    parts: vec![xbabel_core::MessagePart::CodeBlock {
                        source: "fn main() {}".into(),
                        language: Some("rust".into()),
                    }],
                    edited: false,
                    edit_locked: false,
                    own_text: None,
                    delete_locked: false,
                    deleted: false,
                    from_self: true,
                    sender_id: None,
                    sender_name: None,
                    sent_epoch_secs: None,
                },
            ],
        });
        hub.active_stage = Some(ActiveStageInfo {
            event_id: "meet".into(),
            title: "Standup".into(),
            account_id: AccountId("acct".into()),
            context: ContextKind::Work,
            link: MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/standup".into(),
            },
            started_epoch_secs: NEW_YORK_EDGE_EPOCH,
            muted: false,
        });
        let stage_before = hub.active_stage().cloned();
        let placements_before = hub.open_message_placements();
        let blocks_before = hub.open_code_blocks();
        let paint_before = crate::surface::meeting_stage_surface();

        hub.set_section(HubSection::Calendar);

        assert_eq!(hub.section(), HubSection::Calendar);
        assert_eq!(hub.active_stage(), stage_before.as_ref());
        assert_eq!(hub.open_message_placements(), placements_before);
        assert_eq!(
            placements_before,
            vec![MessagePlacement::Left, MessagePlacement::Right]
        );
        assert_eq!(hub.open_code_blocks(), blocks_before);
        assert_eq!(blocks_before[0].source, "fn main() {}");
        assert_eq!(blocks_before[0].language.as_deref(), Some("rust"));
        assert_eq!(blocks_before[0].copy_source, "fn main() {}");
        let paint = crate::surface::meeting_stage_surface();
        assert_eq!(paint, paint_before);
        assert!(paint.provider_page);
        assert_eq!(paint.hub_card, None);
        assert_eq!(
            crate::surface::message_bubble(crate::surface::MessageSide::Own).background,
            crate::surface::ChromeRole::QuietGoldTint.color()
        );
        assert_eq!(
            crate::surface::code_block_card(Some("rust")).surface,
            crate::surface::ChromeRole::Card.color()
        );
    }

    #[test]
    fn a_source_hidden_in_the_left_column_leaves_every_calendar_view() {
        let mut hub = hub_with_zone("UTC");
        hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 6, 15).expect("anchor"));
        // 2026-06-15 12:00 UTC.
        hub.cached_events
            .push(edge_event("noon", 1_781_524_800, "src-work"));

        hub.toggle_calendar_source_shown("src-work");

        for view in [
            CalendarView::Day,
            CalendarView::Week,
            CalendarView::Month,
            CalendarView::Agenda,
        ] {
            hub.set_calendar_view(view);
            assert!(hub.events_for_active_view().is_empty(), "{view:?}");
        }
        assert!(hub.calendar_agenda().is_empty());
        assert!(
            hub.calendar_stage()
                .days
                .iter()
                .all(|d| d.events.is_empty())
        );
    }

    #[test]
    fn a_source_hidden_in_the_left_column_stays_outside_the_calendar() {
        let mut hub = hub_with_zone("UTC");
        let now = Local.timestamp_opt(1_781_524_800, 0).single().expect("now");
        let mut event = edge_event("sprint", now.timestamp(), "src-work");
        event.meeting_links = vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/sprint".into(),
        }];
        hub.store
            .upsert_unified_events(std::slice::from_ref(&event))
            .expect("store");
        hub.cached_events.push(event);
        let agenda = hub.today_agenda(now);
        let slot = hub.today_slot(now);
        let free = hub.call_cockpit_kalender(now).free_slots;
        let recent = hub.search_palette("").expect("palette");
        let hits = hub.search_palette("sprint").expect("palette");
        assert_eq!(agenda.len(), 1);
        assert!(matches!(slot, TodaySlot::Event { .. }));
        assert!(!hits.is_empty());

        hub.toggle_calendar_source_shown("src-work");

        assert_eq!(hub.today_agenda(now), agenda);
        assert_eq!(hub.today_slot(now), slot);
        assert_eq!(hub.call_cockpit_kalender(now).free_slots, free);
        assert_eq!(hub.search_palette("").expect("palette"), recent);
        assert_eq!(hub.search_palette("sprint").expect("palette"), hits);
        hub.select_event("sprint");
        assert!(hub.selected_event().is_some(), "Today opens its inspector");
    }

    #[test]
    fn a_source_switched_off_in_settings_stays_away_everywhere() {
        let mut hub = hub_with_zone("UTC");
        let now = Local.timestamp_opt(1_781_524_800, 0).single().expect("now");
        hub.cached_events
            .push(edge_event("sprint", now.timestamp(), "src-work"));

        hub.config.calendar_sources[0].enabled = false;

        assert!(hub.today_agenda(now).is_empty());
        assert!(hub.calendar_agenda().is_empty());
    }

    #[test]
    fn an_event_of_a_hidden_and_a_switched_off_source_leaves_the_calendar() {
        let mut hub = hub_with_zone("UTC");
        let mut off = hub.config.calendar_sources[0].clone();
        off.id = "src-off".into();
        off.enabled = false;
        hub.config.calendar_sources.push(off);
        let mut event = edge_event("noon", 1_781_524_800, "src-work");
        event.source_ids.push("src-off".into());
        hub.cached_events.push(event);

        hub.toggle_calendar_source_shown("src-work");

        assert!(hub.calendar_events().is_empty());
        assert_eq!(hub.visible_events().len(), 1);
    }

    #[test]
    fn hiding_the_source_of_the_selected_event_closes_its_inspector() {
        let mut hub = hub_with_zone("UTC");
        hub.cached_events
            .push(edge_event("noon", 1_781_524_800, "src-work"));
        hub.select_event("noon");

        hub.toggle_calendar_source_shown("src-work");

        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn a_hidden_source_stays_in_the_left_column_marked_not_shown() {
        let mut hub = hub_with_zone("UTC");

        hub.toggle_calendar_source_shown("src-work");
        let hidden: Vec<(String, bool)> = hub
            .calendar_stage()
            .sources
            .into_iter()
            .map(|s| (s.id, s.shown))
            .collect();
        hub.toggle_calendar_source_shown("src-work");
        let shown_again: Vec<bool> = hub
            .calendar_stage()
            .sources
            .iter()
            .map(|s| s.shown)
            .collect();

        assert_eq!(hidden, vec![("src-work".to_string(), false)]);
        assert_eq!(shown_again, vec![true]);
    }

    fn operating_system_zone_name() -> String {
        let target = std::fs::read_link("/etc/localtime").expect("operating system zone");
        let text = target.to_string_lossy();
        text.rsplit("zoneinfo/")
            .next()
            .expect("IANA name")
            .to_string()
    }

    fn hub_with_zone(time_zone: &str) -> HubController {
        let config = HubConfig {
            time_zone: time_zone.to_string(),
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-work".into(),
                account_id: AccountId("acct".into()),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Work,
                name: "Arbeit".into(),
                color_hex: "#2DD4BF".into(),
                enabled: true,
                writable: false,
                url: String::new(),
                username: None,
            }],
            ..HubConfig::default()
        };
        HubController::boot(
            config,
            Box::new(SqliteHubStore::open_in_memory().expect("store")),
        )
        .expect("boot")
    }

    fn edge_event(id: &str, start_epoch_secs: i64, source_id: &str) -> UnifiedEvent {
        UnifiedEvent {
            id: id.into(),
            title: id.into(),
            start_epoch_secs,
            end_epoch_secs: start_epoch_secs + 1800,
            source_ids: vec![source_id.into()],
            ..UnifiedEvent::default()
        }
    }
}
