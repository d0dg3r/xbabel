use super::*;

impl HubController {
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
    pub fn create_event(&mut self, draft: EventDraft) -> Result<UnifiedEvent, StoreError> {
        let targets = self.resolve_write_targets(&draft.extra_target_source_ids);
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
                    if let Err(msg) = write_event_to_source(src, &*self.secrets, &write) {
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
        let uid = selected
            .ical_uid
            .clone()
            .unwrap_or_else(|| selected.id.clone());

        for src_id in &selected.source_ids {
            if let Some(src) = self
                .config
                .calendar_sources
                .iter()
                .find(|s| &s.id == src_id)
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
    pub(crate) fn account_context_map(&self) -> HashMap<&AccountId, ContextKind> {
        self.config
            .accounts
            .iter()
            .map(|acc| (&acc.id, acc.context))
            .collect()
    }
    pub(crate) fn disabled_source_set(&self) -> HashSet<&str> {
        self.config
            .calendar_sources
            .iter()
            .filter(|s| !s.enabled)
            .map(|s| s.id.as_str())
            .collect()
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
        disabled_sources: &HashSet<&str>,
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
                .all(|id| disabled_sources.contains(id.as_str()))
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
}
