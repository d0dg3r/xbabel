use super::*;

/// Localized Executive Day Header view data for the **Today** section (ADR-0025).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayHeaderSummary {
    pub title: &'static str,
    pub date_label: String,
    pub agenda_count: usize,
    pub unread_total: u32,
    pub agenda_summary: String,
    pub unread_summary: String,
    pub new_event_label: &'static str,
}

/// Temporal status of one **Today** agenda row relative to the reference timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TodayEventTiming {
    Past,
    Now,
    Upcoming,
}

/// One row of the **Today** local-day agenda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayAgendaRow {
    pub event_id: String,
    pub time_label: String,
    pub title: String,
    pub source_color_hex: String,
    pub timing: TodayEventTiming,
    pub platform_label: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayUnreadColumn {
    pub rows: Vec<TodayUnreadRow>,
    pub total_unread: u32,
    pub show_all_chats: bool,
}

/// A **MeetingStage** line: title, that it is running, platform, and Leave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayStageLine {
    pub title: String,
    pub running: String,
    pub leave_label: String,
    pub platform_label: &'static str,
}

/// The next-event slot above the **Today** agenda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TodaySlot {
    Empty,
    Event {
        event_id: String,
        title: String,
        time_label: String,
        relative_time_label: String,
        is_running: bool,
        platform_label: Option<&'static str>,
    },
    /// An active **Call**, with the same actions as the call banner.
    /// `stage_line` is set when a **MeetingStage** stays beside the **Call**.
    Call {
        account_id: AccountId,
        state: CallState,
        label: String,
        actions: CallActions,
        stage_line: Option<TodayStageLine>,
    },
    /// An active **MeetingStage** when no **Call** owns the slot.
    Stage(TodayStageLine),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayUnreadRow {
    pub conversation_id: String,
    pub title: String,
    pub initials: String,
    pub provider_badge: &'static str,
    pub provider_micro_icon: crate::surface::ProviderMicroIcon,
    pub account_badge: String,
    pub unread_count: u32,
    pub latest_line: String,
    /// Direct **Participant** email under the title, when the summary carries one.
    pub direct_participant_email: Option<String>,
}

/// One pending **Babelfish** **DraftProposal** line in the **Today** preview card (ADR-0025).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayDraftPreviewRow {
    pub draft_id: String,
    pub summary: String,
}

/// Compact preview of pending **Babelfish** **DraftProposal**s for the **Today** view (ADR-0025).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayDraftsPreview {
    pub heading: &'static str,
    pub open_label: &'static str,
    pub total_count: usize,
    pub items: Vec<TodayDraftPreviewRow>,
}

/// One persisted web bookmark row shown in the **Today** Quick Links panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayQuickLinkRow {
    pub id: String,
    pub label: String,
    pub url: String,
    pub host: String,
    pub initials: String,
}

impl HubController {
    /// Localized Executive Day Header summary for the local day of `now` in the active **Context**.
    pub fn today_header(&self, now: DateTime<Local>) -> TodayHeaderSummary {
        let day = now.date_naive();
        let agenda_count = self.today_agenda(now).len();
        let unread_total: u32 = self
            .visible_conversations()
            .into_iter()
            .map(|chat| chat.unread_count)
            .sum();
        let weekday_index = day.weekday().num_days_from_monday() as usize;
        let month = self.calendar_month_name(day.month());
        let (date_label, agenda_summary, unread_summary, new_event_label) =
            match self.interface_language {
                InterfaceLanguage::German => {
                    let weekday = [
                        "Montag",
                        "Dienstag",
                        "Mittwoch",
                        "Donnerstag",
                        "Freitag",
                        "Samstag",
                        "Sonntag",
                    ][weekday_index];
                    let date_label = format!("{weekday}, {}. {month}", day.day());
                    let agenda_summary = if agenda_count == 1 {
                        "1 Termin".to_string()
                    } else {
                        format!("{agenda_count} Termine")
                    };
                    let unread_summary = format!("{unread_total} ungelesen");
                    (date_label, agenda_summary, unread_summary, "+ Termin")
                }
                InterfaceLanguage::English => {
                    let weekday = [
                        "Monday",
                        "Tuesday",
                        "Wednesday",
                        "Thursday",
                        "Friday",
                        "Saturday",
                        "Sunday",
                    ][weekday_index];
                    let date_label = format!("{weekday}, {month} {}", day.day());
                    let agenda_summary = if agenda_count == 1 {
                        "1 event".to_string()
                    } else {
                        format!("{agenda_count} events")
                    };
                    let unread_summary = format!("{unread_total} unread");
                    (date_label, agenda_summary, unread_summary, "+ Event")
                }
            };
        TodayHeaderSummary {
            title: self.today_heading(),
            date_label,
            agenda_count,
            unread_total,
            agenda_summary,
            unread_summary,
            new_event_label,
        }
    }

    /// UnifiedEvents on the local calendar day of `now`, in the active Context.
    pub fn today_agenda(&self, now: DateTime<Local>) -> Vec<TodayAgendaRow> {
        let day = now.date_naive();
        let mut events: Vec<&UnifiedEvent> = self
            .visible_events()
            .into_iter()
            .filter(|ev| event_on_local_day(ev, day))
            .collect();
        events.sort_by(|left, right| {
            let left_all_day = left.all_day_date.is_some();
            let right_all_day = right.all_day_date.is_some();
            right_all_day.cmp(&left_all_day).then_with(|| {
                if left_all_day && right_all_day {
                    left.title.cmp(&right.title)
                } else {
                    left.start_epoch_secs
                        .cmp(&right.start_epoch_secs)
                        .then_with(|| left.title.cmp(&right.title))
                }
            })
        });
        let now_secs = now.timestamp();
        events
            .into_iter()
            .map(|ev| TodayAgendaRow {
                event_id: ev.id.clone(),
                time_label: self.agenda_time_label(ev),
                title: ev.title.clone(),
                source_color_hex: self.first_source_color(ev),
                timing: classify_today_event_timing(ev, now_secs),
                platform_label: ev
                    .meeting_links
                    .first()
                    .map(|link| meeting_platform_label(link.platform)),
            })
            .collect()
    }

    /// Live **Call** or **MeetingStage** ahead of the next joinable **UnifiedEvent**.
    /// A **Call** keeps a **MeetingStage** as `stage_line`. Neither is filtered by **Context**.
    pub fn today_slot(&self, now: DateTime<Local>) -> TodaySlot {
        if let Some(banner) = self.call_banner.as_ref().filter(|banner| {
            matches!(
                banner.state,
                CallState::RingingIncoming | CallState::Dialing | CallState::Connected
            )
        }) {
            return TodaySlot::Call {
                account_id: banner.account_id.clone(),
                state: banner.state,
                label: self.call_banner_label(
                    banner.state,
                    &self.account_display_name(&banner.account_id),
                ),
                actions: self.call_actions(),
                stage_line: self.active_stage.as_ref().map(|stage| {
                    today_stage_line(
                        stage,
                        self.meeting_stage_running_label(),
                        self.meeting_stage_leave_label(),
                    )
                }),
            };
        }
        if let Some(stage) = &self.active_stage {
            return TodaySlot::Stage(today_stage_line(
                stage,
                self.meeting_stage_running_label(),
                self.meeting_stage_leave_label(),
            ));
        }
        let day = now.date_naive();
        let now_secs = now.timestamp();
        let mut events: Vec<&UnifiedEvent> = self
            .visible_events()
            .into_iter()
            .filter(|ev| {
                ev.all_day_date.is_none()
                    && event_on_local_day(ev, day)
                    && ev.end_epoch_secs > now_secs
                    && !ev.meeting_links.is_empty()
            })
            .collect();
        events.sort_by_key(|ev| ev.start_epoch_secs);
        let Some(ev) = events.into_iter().next() else {
            return TodaySlot::Empty;
        };
        let is_running = now_secs >= ev.start_epoch_secs;
        let relative_time_label = self.today_slot_relative_time(ev, now_secs);
        let platform_label = ev
            .meeting_links
            .first()
            .map(|link| meeting_platform_label(link.platform));
        TodaySlot::Event {
            event_id: ev.id.clone(),
            title: ev.title.clone(),
            time_label: self.agenda_time_label(ev),
            relative_time_label,
            is_running,
            platform_label,
        }
    }

    /// Join the slot's UnifiedEvent and leave the section on Today.
    pub fn join_today_slot(&mut self, now: DateTime<Local>) -> Result<(), ProviderError> {
        let TodaySlot::Event { event_id, .. } = self.today_slot(now) else {
            return Err(ProviderError::new(self.today_nothing_to_join()));
        };
        self.join_event_meeting(&event_id, now.timestamp())?;
        Ok(())
    }

    /// The 5-minute reminder banner. **Today** omits it; the due reminder itself stays.
    pub fn reminder_banner(&self) -> Option<&DueReminder> {
        if self.section == HubSection::Today {
            None
        } else {
            self.active_reminder()
        }
    }

    /// The stage bar. **Today** omits it so Leave lives in the slot.
    pub fn stage_bar(&self) -> Option<&ActiveStageInfo> {
        if self.section == HubSection::Today {
            None
        } else {
            self.active_stage.as_ref()
        }
    }

    /// The call banner. **Today** omits it so the slot is the only Call control set.
    /// **Calls** omits it during an active Call so the cockpit is the only Call control set.
    pub fn call_bar(&self) -> Option<&CallBanner> {
        let suppressed_on_calls = self.section == HubSection::Calls
            && self.call_banner.as_ref().is_some_and(|banner| {
                matches!(
                    banner.state,
                    xbabel_core::CallState::Dialing | xbabel_core::CallState::Connected
                )
            });
        if self.section == HubSection::Today || suppressed_on_calls {
            None
        } else {
            self.call_banner.as_ref()
        }
    }

    /// Tag/Woche/Monat/Agenda stay on the Calendar work surface.
    pub fn shows_calendar_view_controls(&self) -> bool {
        self.section == HubSection::Calendar
    }

    /// Babelfish drafts stay on the Calendar inspector.
    pub fn event_babelfish_actions_visible(&self) -> bool {
        self.section != HubSection::Today && self.babelfish_enabled()
    }

    fn first_source_color(&self, ev: &UnifiedEvent) -> String {
        let Some(source_id) = ev.source_ids.first() else {
            return String::new();
        };
        self.config
            .calendar_sources
            .iter()
            .find(|source| source.id == *source_id)
            .map(|source| source.color_hex.clone())
            .unwrap_or_default()
    }

    pub fn today_unread_column(&self) -> TodayUnreadColumn {
        let unread: Vec<&ConversationSummary> = self
            .visible_conversations()
            .into_iter()
            .filter(|chat| chat.unread_count > 0)
            .collect();
        let total_unread = unread.iter().map(|chat| chat.unread_count).sum();
        let rows = unread
            .into_iter()
            .take(5)
            .map(|chat| {
                let provider = self.provider_of_account(&chat.account_id);
                let provider_micro_icon = crate::surface::provider_micro_icon(&provider);
                TodayUnreadRow {
                    conversation_id: chat.id.clone(),
                    title: chat.title.clone(),
                    initials: super::frame::initials_from_name(&chat.title),
                    provider_badge: provider_micro_icon.code,
                    provider_micro_icon,
                    account_badge: self.account_display_name(&chat.account_id),
                    unread_count: chat.unread_count,
                    latest_line: chat.latest_line.clone(),
                    direct_participant_email: Self::direct_participant_email_line(chat),
                }
            })
            .collect();
        TodayUnreadColumn {
            rows,
            total_unread,
            show_all_chats: false,
        }
    }

    pub fn open_today_all_chats(&mut self) {
        self.set_section(HubSection::Chats);
    }

    /// Pending **Babelfish** **DraftProposal**s in the active **Context** for the **Today** card.
    pub fn today_drafts_preview(&self) -> Option<TodayDraftsPreview> {
        let drafts = self.list_drafts_for_active_context().ok()?;
        if drafts.is_empty() {
            return None;
        }
        let total_count = drafts.len();
        let items = drafts
            .into_iter()
            .take(3)
            .map(|draft| {
                let summary = draft
                    .title
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .or_else(|| draft.body.lines().map(str::trim).find(|s| !s.is_empty()))
                    .unwrap_or_default()
                    .to_string();
                TodayDraftPreviewRow {
                    draft_id: draft.id,
                    summary,
                }
            })
            .collect();
        Some(TodayDraftsPreview {
            heading: self.today_drafts_heading(),
            open_label: self.today_open_drafts(),
            total_count,
            items,
        })
    }

    /// Jump from the **Today** draft preview card directly to **Drafts**.
    pub fn open_today_drafts(&mut self) {
        self.set_section(HubSection::Drafts);
    }

    /// Persisted Quick Links for the **Today** panel, filtered by the active **Context**.
    pub fn today_quick_links(&self) -> Vec<TodayQuickLinkRow> {
        self.config
            .quick_links
            .iter()
            .filter(|entry| {
                matches!(
                    (self.context_filter, entry.context),
                    (ContextFilter::All, _)
                        | (_, None)
                        | (ContextFilter::Work, Some(ContextKind::Work))
                        | (ContextFilter::Personal, Some(ContextKind::Personal))
                )
            })
            .map(quick_link_row)
            .collect()
    }

    /// Adds a Quick Link to `HubConfig` and persists it.
    pub fn add_today_quick_link(
        &mut self,
        label: &str,
        url: &str,
    ) -> Result<TodayQuickLinkRow, ProviderError> {
        let (normalized_url, host) = normalize_quick_link_url(url).map_err(ProviderError::new)?;
        let trimmed_label = label.trim();
        let final_label = if trimmed_label.is_empty() {
            host.clone()
        } else {
            trimmed_label.to_string()
        };
        let mut next_num = self.config.quick_links.len() + 1;
        while self
            .config
            .quick_links
            .iter()
            .any(|item| item.id == format!("ql-{next_num}"))
        {
            next_num += 1;
        }
        let context = match self.context_filter {
            ContextFilter::All => None,
            ContextFilter::Work => Some(ContextKind::Work),
            ContextFilter::Personal => Some(ContextKind::Personal),
        };
        let entry = xbabel_store::QuickLinkConfig {
            id: format!("ql-{next_num}"),
            label: final_label,
            url: normalized_url,
            context,
        };
        let row = quick_link_row(&entry);
        self.config.quick_links.push(entry);
        self.persist_config()
            .map_err(|err| ProviderError::new(err.to_string()))?;
        Ok(row)
    }

    /// Removes a persisted Quick Link by `id` and saves `HubConfig`.
    pub fn remove_today_quick_link(&mut self, id: &str) -> Result<bool, ProviderError> {
        let before = self.config.quick_links.len();
        self.config.quick_links.retain(|entry| entry.id != id);
        if self.config.quick_links.len() == before {
            return Ok(false);
        }
        self.persist_config()
            .map_err(|err| ProviderError::new(err.to_string()))?;
        Ok(true)
    }

    /// Resolves a saved Quick Link URL by `id` for opening in the browser.
    pub fn today_quick_link_url(&self, id: &str) -> Option<String> {
        self.config
            .quick_links
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| entry.url.clone())
    }

    pub fn today_quick_links_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Quick Links",
        }
    }

    pub fn today_quick_links_add_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Link hinzufügen",
            InterfaceLanguage::English => "Add link",
        }
    }

    pub fn today_quick_links_label_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Name (optional)",
            InterfaceLanguage::English => "Label (optional)",
        }
    }

    pub fn today_quick_links_url_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "https://…",
        }
    }

    pub fn today_quick_links_save_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Speichern",
            InterfaceLanguage::English => "Save",
        }
    }

    pub fn today_quick_links_remove_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Link entfernen",
            InterfaceLanguage::English => "Remove link",
        }
    }

    pub fn today_quick_links_empty(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Noch keine Quick Links gespeichert",
            InterfaceLanguage::English => "No quick links saved yet",
        }
    }

    pub fn open_today_unread(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        let section = self
            .visible_conversations()
            .into_iter()
            .find(|chat| chat.id == conversation_id)
            .map(|chat| match chat.kind {
                ConversationKind::Group | ConversationKind::MeetingChat => HubSection::Groups,
                _ => HubSection::Chats,
            })
            .unwrap_or(HubSection::Chats);
        self.open_conversation(conversation_id)?;
        self.set_section(section);
        Ok(())
    }

    /// «Zur Agenda» returns Today to the agenda.
    pub fn clear_today_selection(&mut self) {
        self.selected_event_id = None;
    }

    /// Esc on Today. A closed palette clears the selection; an open one does not.
    pub fn on_today_escape(&mut self, palette_open: bool) {
        if palette_open {
            return;
        }
        self.clear_today_selection();
    }

    /// Join on the selected UnifiedEvent.
    /// All-day: join target and the local day still in progress.
    /// Timed: join target and `end` still after `now`.
    pub fn selected_event_offers_join(&self, now: DateTime<Local>) -> bool {
        self.selected_event().is_some_and(|ev| {
            if ev.meeting_links.is_empty() {
                return false;
            }
            if ev.all_day_date.is_some() {
                return event_on_local_day(ev, now.date_naive());
            }
            ev.end_epoch_secs > now.timestamp()
        })
    }

    fn today_slot_relative_time(&self, ev: &UnifiedEvent, now_secs: i64) -> String {
        let is_running = now_secs >= ev.start_epoch_secs;
        let secs = if is_running {
            (ev.end_epoch_secs - now_secs).max(0)
        } else {
            (ev.start_epoch_secs - now_secs).max(0)
        };
        let duration = match self.interface_language {
            InterfaceLanguage::German => {
                if secs < 60 {
                    "< 1 Min.".to_string()
                } else if secs < 3600 {
                    format!("{} Min.", secs / 60)
                } else {
                    let hours = secs / 3600;
                    let mins = (secs % 3600) / 60;
                    if mins == 0 {
                        format!("{hours} Std.")
                    } else {
                        format!("{hours} Std. {mins} Min.")
                    }
                }
            }
            InterfaceLanguage::English => {
                if secs < 60 {
                    "< 1 min".to_string()
                } else if secs < 3600 {
                    format!("{} min", secs / 60)
                } else {
                    let hours = secs / 3600;
                    let mins = (secs % 3600) / 60;
                    if mins == 0 {
                        format!("{hours} h")
                    } else {
                        format!("{hours} h {mins} min")
                    }
                }
            }
        };
        match (self.interface_language, is_running) {
            (InterfaceLanguage::German, true) => format!("Läuft · noch {duration}"),
            (InterfaceLanguage::German, false) => format!("in {duration}"),
            (InterfaceLanguage::English, true) => format!("Running · {duration} left"),
            (InterfaceLanguage::English, false) => format!("in {duration}"),
        }
    }

    fn agenda_time_label(&self, ev: &UnifiedEvent) -> String {
        if let Some(day) = &ev.all_day_date {
            return format!("{} {}", self.today_all_day(), self.visible_iso_date(day));
        }
        let start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
            .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
            .unwrap_or_default();
        let end = DateTime::from_timestamp(ev.end_epoch_secs, 0)
            .map(|dt| dt.with_timezone(&Local).format("%H:%M").to_string())
            .unwrap_or_default();
        format!("{start}–{end}")
    }
}

fn today_stage_line(stage: &ActiveStageInfo, running: &str, leave: &str) -> TodayStageLine {
    TodayStageLine {
        title: stage.title.clone(),
        running: running.into(),
        leave_label: leave.into(),
        platform_label: meeting_platform_label(stage.link.platform),
    }
}

fn quick_link_row(entry: &xbabel_store::QuickLinkConfig) -> TodayQuickLinkRow {
    let host = extract_quick_link_host(&entry.url).unwrap_or_else(|| entry.url.clone());
    let initials = quick_link_host_initials(&host);
    TodayQuickLinkRow {
        id: entry.id.clone(),
        label: entry.label.clone(),
        url: entry.url.clone(),
        host,
        initials,
    }
}

fn normalize_quick_link_url(raw: &str) -> Result<(String, String), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Quick Link URL is empty.".into());
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err("Quick Link URL must not contain whitespace.".into());
    }
    let normalized = if let Some((scheme, rest)) = trimmed.split_once("://") {
        if scheme.eq_ignore_ascii_case("http") {
            format!("http://{rest}")
        } else if scheme.eq_ignore_ascii_case("https") {
            format!("https://{rest}")
        } else {
            return Err("Only http:// and https:// URLs are supported.".into());
        }
    } else {
        let authority_end = trimmed.find(['/', '?', '#']).unwrap_or(trimmed.len());
        let head = &trimmed[..authority_end];
        if let Some((before_colon, after_colon)) = head.split_once(':') {
            let is_port = !before_colon.is_empty()
                && !after_colon.is_empty()
                && after_colon.chars().all(|c| c.is_ascii_digit());
            if !is_port {
                return Err("Only http:// and https:// URLs are supported.".into());
            }
        }
        format!("https://{trimmed}")
    };
    let host = extract_quick_link_host(&normalized)
        .ok_or_else(|| "Quick Link URL is missing a valid host.".to_string())?;
    Ok((normalized, host))
}

fn extract_quick_link_host(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() {
        return None;
    }
    let host_port = authority
        .rsplit_once('@')
        .map(|(_, hp)| hp)
        .unwrap_or(authority);
    let host = if host_port.starts_with('[') {
        let end = host_port.find(']')?;
        &host_port[..=end]
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    if host.is_empty() {
        None
    } else {
        Some(host.to_ascii_lowercase())
    }
}

fn quick_link_host_initials(host: &str) -> String {
    let stripped = host.strip_prefix("www.").unwrap_or(host);
    let primary = stripped.split('.').next().unwrap_or(stripped);
    primary
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

fn classify_today_event_timing(ev: &UnifiedEvent, now_secs: i64) -> TodayEventTiming {
    if ev.all_day_date.is_some() {
        return TodayEventTiming::Upcoming;
    }
    if ev.end_epoch_secs <= now_secs {
        TodayEventTiming::Past
    } else if ev.start_epoch_secs <= now_secs {
        TodayEventTiming::Now
    } else {
        TodayEventTiming::Upcoming
    }
}

pub(crate) fn meeting_platform_label(platform: MeetingPlatform) -> &'static str {
    match platform {
        MeetingPlatform::Teams => "Teams",
        MeetingPlatform::Jitsi => "Jitsi",
        MeetingPlatform::GoogleMeet => "Google Meet",
        MeetingPlatform::Zoom => "Zoom",
        MeetingPlatform::NextcloudTalk => "Nextcloud Talk",
        MeetingPlatform::BigBlueButton => "BigBlueButton",
        MeetingPlatform::Sip => "SIP",
    }
}

/// Whether an open window should repaint **Today** for a new local calendar day.
pub fn local_day_changed(noted: NaiveDate, now: DateTime<Local>) -> bool {
    now.date_naive() != noted
}

/// Same local calendar date the calendar grid uses (`chrono` Local).
fn event_on_local_day(ev: &UnifiedEvent, day: NaiveDate) -> bool {
    if let Some(day_str) = &ev.all_day_date
        && let Ok(start_d) = NaiveDate::parse_from_str(day_str, "%Y-%m-%d")
    {
        let end_d = ev
            .all_day_end_date
            .as_deref()
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
            .unwrap_or_else(|| start_d + Duration::days(1));
        return day >= start_d && day < end_d;
    }

    let local_start = DateTime::from_timestamp(ev.start_epoch_secs, 0)
        .map(|dt| dt.with_timezone(&Local).date_naive());
    let local_end = DateTime::from_timestamp(ev.end_epoch_secs.max(ev.start_epoch_secs), 0)
        .map(|dt| dt.with_timezone(&Local).date_naive());
    match (local_start, local_end) {
        (Some(start), Some(end)) => day >= start && day <= end,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn english_today_slot_names_an_incoming_call() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("personal".into()),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        hub.receive_incoming_call(&AccountId("personal".into()), 10);
        match hub.today_slot(now) {
            super::TodaySlot::Call { label, .. } => {
                assert_eq!(label, "Call incoming · Privat");
            }
            other => panic!("expected a call slot, got {other:?}"),
        }
    }

    #[test]
    fn today_starts_with_no_selected_unified_event() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));

        assert_eq!(hub.section(), HubSection::Today);
        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn selecting_an_agenda_row_selects_that_unified_event() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));
        hub.cached_events
            .push(timed_event("review", "Review", 14, 0));

        let planung = hub
            .today_agenda(now)
            .into_iter()
            .find(|row| row.title == "Planung")
            .expect("planung row");
        hub.select_event(&planung.event_id);

        assert_eq!(
            hub.selected_event().map(|ev| ev.id.as_str()),
            Some("planung")
        );
    }

    #[test]
    fn selecting_an_agenda_row_keeps_the_unread_column() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));
        hub.cached_conversations.push(ConversationSummary {
            id: "chat".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ungelesen".into(),
            unread_count: 2,
            latest_line: "ping".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.select_event("planung");

        let titles: Vec<String> = hub
            .today_unread_column()
            .rows
            .into_iter()
            .map(|row| row.title)
            .collect();
        assert_eq!(titles, vec!["Ungelesen".to_string()]);
    }

    #[test]
    fn today_unread_row_omits_direct_participant_email() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_conversations.push(ConversationSummary {
            id: "chat-ada".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 1,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@example.com".into()),
            direct_participant_id: None,
        });

        let row = hub
            .today_unread_column()
            .rows
            .into_iter()
            .next()
            .expect("unread row");
        assert_eq!(row.title, "Ada");
        assert_eq!(
            row.direct_participant_email.as_deref(),
            Some("ada@example.com")
        );
        assert_eq!(row.latest_line, "Ship the hub");
        assert_eq!(row.account_badge, "Work");
        assert!(!row.title.contains("ada@example.com"));
        assert!(!row.account_badge.contains("ada@example.com"));
    }

    #[test]
    fn zur_agenda_clears_the_today_selection() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));
        hub.select_event("planung");

        hub.clear_today_selection();

        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn escape_clears_the_today_selection_while_the_palette_is_closed() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));
        hub.select_event("planung");

        hub.on_today_escape(false);

        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn escape_keeps_the_today_selection_while_the_palette_is_open() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));
        hub.select_event("planung");

        hub.on_today_escape(true);

        assert_eq!(
            hub.selected_event().map(|ev| ev.id.as_str()),
            Some("planung")
        );
    }

    #[test]
    fn leaving_today_clears_the_selection() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));
        hub.select_event("planung");

        hub.set_section(HubSection::Calendar);

        assert_eq!(hub.section(), HubSection::Calendar);
        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn returning_to_today_clears_a_calendar_selection() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));
        hub.set_section(HubSection::Calendar);
        hub.select_event("planung");

        hub.set_section(HubSection::Today);

        assert_eq!(hub.section(), HubSection::Today);
        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn palette_heute_opens_today_with_nothing_selected() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));
        hub.set_section(HubSection::Calendar);
        hub.select_event("planung");
        let command = PaletteItem::Command {
            id: "cmd-jump-today",
            label: "Heute",
            hint: "Navigation",
            action: QuickCommand::JumpToday,
        };

        hub.execute_palette_item(&command, 1_700_000_000)
            .expect("execute heute");

        assert_eq!(hub.section(), HubSection::Today);
        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn palette_new_event_leaves_today_with_nothing_selected() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));
        hub.select_event("planung");
        let command = PaletteItem::Command {
            id: "cmd-new-event",
            label: "Neuer Termin",
            hint: "Kalender",
            action: QuickCommand::NewEvent,
        };

        hub.execute_palette_item(&command, 1_700_000_000)
            .expect("execute new event");

        assert_eq!(hub.section(), HubSection::Calendar);
        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn finishing_a_connected_call_leaves_today_with_nothing_selected() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));
        hub.select_event("planung");
        hub.cached_conversations.push(direct_chat("ada", "work"));
        hub.note_live_session(AccountId("work".into()), 9222);
        hub.attach_call_provider(Box::new(ReportedCall {
            account_id: AccountId("work".into()),
            state: CallState::Connected,
        }));

        hub.place_call("ada").expect("connect");

        assert_eq!(hub.section(), HubSection::Calls);
        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn palette_event_jump_then_heute_shows_the_agenda() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));
        hub.cached_events.push(timed_event("retro", "Retro", 11, 0));
        hub.select_event("planung");
        let jump = PaletteItem::Event {
            event_id: "retro".into(),
            title: "Retro".into(),
            subtitle: String::new(),
            has_meeting_link: false,
        };

        hub.execute_palette_item(&jump, 1_700_000_000)
            .expect("jump");
        assert_eq!(hub.section(), HubSection::Calendar);
        assert_eq!(hub.selected_event().map(|ev| ev.id.as_str()), Some("retro"));

        let heute = PaletteItem::Command {
            id: "cmd-jump-today",
            label: "Heute",
            hint: "Navigation",
            action: QuickCommand::JumpToday,
        };
        hub.execute_palette_item(&heute, 1_700_000_000)
            .expect("heute");

        assert_eq!(hub.section(), HubSection::Today);
        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn palette_join_next_then_heute_shows_the_agenda() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 18, 0, 0)
            .single()
            .expect("now");
        hub.cached_events
            .push(timed_event("planung", "Planung", 9, 0));
        let mut tomorrow = timed_on("morgen", "Morgen", 2026, 6, 16, 9, 0);
        tomorrow.meeting_links = vec![join_link("https://meet.jit.si/morgen")];
        hub.cached_events.push(tomorrow);
        hub.select_event("planung");
        let join_cmd = PaletteItem::Command {
            id: "cmd-join-next",
            label: "Nächstes Meeting beitreten",
            hint: "Smart-Join",
            action: QuickCommand::JoinNextMeeting,
        };

        hub.execute_palette_item(&join_cmd, now.timestamp())
            .expect("join next");
        assert_eq!(hub.section(), HubSection::Calendar);
        assert_eq!(
            hub.selected_event().map(|ev| ev.id.as_str()),
            Some("morgen")
        );

        let heute = PaletteItem::Command {
            id: "cmd-jump-today",
            label: "Heute",
            hint: "Navigation",
            action: QuickCommand::JumpToday,
        };
        hub.execute_palette_item(&heute, now.timestamp())
            .expect("heute");

        assert_eq!(hub.section(), HubSection::Today);
        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn context_change_clears_the_selection_when_the_event_is_hidden() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        push_timed(&mut hub, "arbeit", "Arbeit", (2026, 6, 15, 9, 0), "work");
        push_timed(
            &mut hub,
            "privat",
            "Privat",
            (2026, 6, 15, 10, 0),
            "personal",
        );
        hub.select_event("privat");

        hub.set_context_filter(ContextFilter::Work);

        assert!(hub.selected_event().is_none());
    }

    #[test]
    fn timed_unified_event_ending_now_offers_no_join() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut review = timed_event("review", "Review", 9, 0);
        review.end_epoch_secs = now.timestamp();
        review.meeting_links = vec![join_link("https://meet.jit.si/review")];
        hub.cached_events.push(review);
        hub.select_event("review");

        assert!(!hub.selected_event_offers_join(now));
    }

    #[test]
    fn all_day_unified_event_with_a_join_target_offers_join_during_that_local_day() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 18, 0, 0)
            .single()
            .expect("now");
        let mut block = all_day_event("block", "Block");
        block.meeting_links = vec![join_link("https://meet.jit.si/block")];
        hub.cached_events.push(block);
        hub.select_event("block");

        assert!(hub.selected_event_offers_join(now));
    }

    #[test]
    fn all_day_unified_event_offers_no_join_once_that_local_day_has_ended() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 16, 0, 30, 0)
            .single()
            .expect("next day");
        let mut block = all_day_event("block", "Block");
        block.meeting_links = vec![join_link("https://meet.jit.si/block")];
        hub.cached_events.push(block);
        hub.select_event("block");

        assert!(!hub.selected_event_offers_join(now));
    }

    #[test]
    fn all_day_unified_event_without_a_join_target_offers_no_join() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");
        hub.cached_events.push(all_day_event("block", "Block"));
        hub.select_event("block");

        assert!(!hub.selected_event_offers_join(now));
    }

    #[test]
    fn timed_unified_event_still_ending_after_now_offers_join() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");
        let mut planung = timed_event("planung", "Planung", 14, 0);
        planung.meeting_links = vec![join_link("https://meet.jit.si/planung")];
        hub.cached_events.push(planung);
        hub.select_event("planung");

        assert!(hub.selected_event_offers_join(now));
    }

    #[test]
    fn timed_unified_event_without_a_join_target_offers_no_join() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");
        hub.cached_events.push(timed_event("fokus", "Fokus", 14, 0));
        hub.select_event("fokus");

        assert!(!hub.selected_event_offers_join(now));
    }

    #[test]
    fn joining_the_selected_unified_event_stays_on_today_and_keeps_the_selection() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");
        let mut planung = timed_event("planung", "Planung", 14, 0);
        planung.meeting_links = vec![join_link("https://meet.jit.si/planung")];
        hub.cached_events.push(planung);
        hub.select_event("planung");

        hub.join_event_meeting("planung", now.timestamp())
            .expect("join");

        assert_eq!(hub.section(), HubSection::Today);
        assert_eq!(
            hub.selected_event().map(|ev| ev.id.as_str()),
            Some("planung")
        );
        assert_eq!(
            hub.active_stage().map(|stage| stage.event_id.as_str()),
            Some("planung")
        );
    }

    #[test]
    fn empty_local_day_reports_an_empty_agenda() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("local noon");
        let tomorrow = now.date_naive() + Duration::days(1);
        let start = tomorrow
            .and_hms_opt(9, 0, 0)
            .expect("tomorrow morning")
            .and_local_timezone(Local)
            .single()
            .expect("tomorrow start");
        hub.cached_events.push(UnifiedEvent {
            id: "tomorrow".into(),
            title: "Morgen".into(),
            start_epoch_secs: start.timestamp(),
            end_epoch_secs: start.timestamp() + 3600,
            source_accounts: Vec::new(),
            ..UnifiedEvent::default()
        });

        assert!(hub.today_agenda(now).is_empty());
    }

    #[test]
    fn ended_unified_event_stays_on_the_local_day_agenda() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 15, 0, 0)
            .single()
            .expect("now");
        let start = Local
            .with_ymd_and_hms(2026, 6, 15, 8, 0, 0)
            .single()
            .expect("start");
        let end = Local
            .with_ymd_and_hms(2026, 6, 15, 9, 0, 0)
            .single()
            .expect("end");
        hub.cached_events.push(UnifiedEvent {
            id: "past".into(),
            title: "Review".into(),
            start_epoch_secs: start.timestamp(),
            end_epoch_secs: end.timestamp(),
            ..UnifiedEvent::default()
        });

        let titles: Vec<String> = hub
            .today_agenda(now)
            .into_iter()
            .map(|row| row.title)
            .collect();
        assert_eq!(titles, vec!["Review".to_string()]);
    }

    #[test]
    fn agenda_lists_only_the_local_day_in_the_active_context() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");

        push_timed(&mut hub, "arbeit", "Arbeit", (2026, 6, 15, 9, 0), "work");
        push_timed(
            &mut hub,
            "privat",
            "Privat",
            (2026, 6, 15, 10, 0),
            "personal",
        );
        push_timed(&mut hub, "morgen", "Morgen", (2026, 6, 16, 9, 0), "work");
        push_timed(&mut hub, "gestern", "Gestern", (2026, 6, 14, 9, 0), "work");
        hub.cached_events.push(UnifiedEvent {
            id: "block".into(),
            title: "Block".into(),
            all_day_date: Some("2026-06-15".into()),
            all_day_end_date: Some("2026-06-16".into()),
            source_accounts: vec![AccountId("work".into())],
            ..UnifiedEvent::default()
        });
        hub.cached_events.push(UnifiedEvent {
            id: "spanne".into(),
            title: "Spanne".into(),
            all_day_date: Some("2026-06-14".into()),
            all_day_end_date: Some("2026-06-16".into()),
            source_accounts: vec![AccountId("work".into())],
            ..UnifiedEvent::default()
        });
        hub.cached_events.push(UnifiedEvent {
            id: "frei".into(),
            title: "Frei".into(),
            all_day_date: Some("2026-06-14".into()),
            all_day_end_date: Some("2026-06-15".into()),
            source_accounts: vec![AccountId("work".into())],
            ..UnifiedEvent::default()
        });

        let mut titles: Vec<String> = hub
            .today_agenda(now)
            .into_iter()
            .map(|row| row.title)
            .collect();
        titles.sort();
        assert_eq!(
            titles,
            vec![
                "Arbeit".to_string(),
                "Block".to_string(),
                "Spanne".to_string()
            ]
        );
    }

    #[test]
    fn agenda_orders_all_day_by_title_then_timed_by_start() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 16, 0, 0)
            .single()
            .expect("now");
        hub.cached_events
            .push(timed_event("mittag", "Mittag", 14, 0));
        hub.cached_events.push(all_day_event("zebra", "Zebra"));
        hub.cached_events
            .push(timed_event("zweite", "Zweite", 9, 0));
        hub.cached_events.push(all_day_event("alpha", "Alpha"));
        hub.cached_events.push(timed_event("erste", "Erste", 9, 0));

        let titles: Vec<String> = hub
            .today_agenda(now)
            .into_iter()
            .map(|row| row.title)
            .collect();
        assert_eq!(
            titles,
            vec![
                "Alpha".to_string(),
                "Zebra".to_string(),
                "Erste".to_string(),
                "Zweite".to_string(),
                "Mittag".to_string()
            ]
        );
    }

    #[test]
    fn agenda_row_exposes_time_or_all_day_title_and_first_source_color() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            calendar_sources: vec![
                source("gold", "work", ContextKind::Work, "#F5C542"),
                source("teal", "work", ContextKind::Work, "#2DD4BF"),
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");
        let mut planung = timed_event("planung", "Planung", 9, 0);
        planung.source_ids = vec!["teal".into(), "gold".into()];
        planung.source_accounts = vec![AccountId("work".into())];
        hub.cached_events.push(planung);
        let mut feiertag = all_day_event("feiertag", "Feiertag");
        feiertag.source_ids = vec!["gold".into()];
        feiertag.source_accounts = vec![AccountId("work".into())];
        hub.cached_events.push(feiertag);

        let agenda = hub.today_agenda(now);
        let planung = agenda
            .iter()
            .find(|row| row.title == "Planung")
            .expect("planung");
        assert_eq!(planung.time_label, "09:00–10:00");
        assert_eq!(planung.source_color_hex, "#2DD4BF");
        let feiertag = agenda
            .iter()
            .find(|row| row.title == "Feiertag")
            .expect("feiertag");
        assert_eq!(feiertag.time_label, "ganztägig 15.06.2026");
        assert_eq!(feiertag.source_color_hex, "#F5C542");
    }

    #[test]
    fn later_now_on_the_next_local_date_replaces_the_agenda() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events
            .push(timed_on("montag", "Montag", 2026, 6, 15, 10, 0));
        hub.cached_events
            .push(timed_on("dienstag", "Dienstag", 2026, 6, 16, 10, 0));
        let monday = Local
            .with_ymd_and_hms(2026, 6, 15, 23, 30, 0)
            .single()
            .expect("monday");
        let tuesday = Local
            .with_ymd_and_hms(2026, 6, 16, 0, 30, 0)
            .single()
            .expect("tuesday");

        let monday_titles = titles_at(&hub, monday);
        let tuesday_titles = titles_at(&hub, tuesday);
        assert_eq!(monday_titles, vec!["Montag".to_string()]);
        assert_eq!(tuesday_titles, vec!["Dienstag".to_string()]);
    }

    #[test]
    fn in_progress_unified_event_occupies_the_slot_ahead_of_a_later_one() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut standup = timed_event("standup", "Standup", 9, 0);
        standup.end_epoch_secs = standup.start_epoch_secs + 2 * 3600;
        standup.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        let mut review = timed_event("review", "Review", 14, 0);
        review.meeting_links = vec![join_link("https://meet.jit.si/review")];
        hub.cached_events.push(standup);
        hub.cached_events.push(review);

        assert_eq!(
            hub.today_slot(now),
            super::TodaySlot::Event {
                event_id: "standup".into(),
                title: "Standup".into(),
                time_label: "09:00–11:00".into(),
                relative_time_label: "Läuft · noch 1 Std.".into(),
                is_running: true,
                platform_label: Some("Jitsi"),
            }
        );
    }

    #[test]
    fn earliest_later_unified_event_occupies_the_slot_after_an_earlier_one_ended() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");
        let mut ended = timed_event("ended", "Review", 9, 0);
        ended.meeting_links = vec![join_link("https://meet.jit.si/ended")];
        let mut planung = timed_event("planung", "Planung", 14, 0);
        planung.meeting_links = vec![join_link("https://meet.jit.si/planung")];
        let mut spaeter = timed_event("spaeter", "Spaeter", 16, 0);
        spaeter.meeting_links = vec![join_link("https://meet.jit.si/spaeter")];
        hub.cached_events.push(spaeter);
        hub.cached_events.push(ended);
        hub.cached_events.push(planung);

        assert_eq!(
            hub.today_slot(now),
            super::TodaySlot::Event {
                event_id: "planung".into(),
                title: "Planung".into(),
                time_label: "14:00–15:00".into(),
                relative_time_label: "in 2 Std.".into(),
                is_running: false,
                platform_label: Some("Jitsi"),
            }
        );
    }

    #[test]
    fn unified_event_without_a_join_target_does_not_occupy_the_slot() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut focus = timed_event("focus", "Fokus", 9, 0);
        focus.end_epoch_secs = focus.start_epoch_secs + 2 * 3600;
        let mut call = timed_event("call", "Call", 14, 0);
        call.meeting_links = vec![join_link("https://meet.jit.si/call")];
        hub.cached_events.push(focus);
        hub.cached_events.push(call);

        assert_eq!(
            hub.today_slot(now),
            super::TodaySlot::Event {
                event_id: "call".into(),
                title: "Call".into(),
                time_label: "14:00–15:00".into(),
                relative_time_label: "in 4 Std.".into(),
                is_running: false,
                platform_label: Some("Jitsi"),
            }
        );
    }

    #[test]
    fn all_day_unified_event_does_not_occupy_the_slot() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
            .single()
            .expect("now");
        let midnight = Local
            .with_ymd_and_hms(2026, 6, 15, 0, 0, 0)
            .single()
            .expect("midnight");
        hub.cached_events.push(UnifiedEvent {
            id: "block".into(),
            title: "Block".into(),
            start_epoch_secs: midnight.timestamp(),
            end_epoch_secs: midnight.timestamp() + 24 * 3600,
            all_day_date: Some("2026-06-15".into()),
            all_day_end_date: Some("2026-06-16".into()),
            meeting_links: vec![join_link("https://meet.jit.si/block")],
            ..UnifiedEvent::default()
        });
        let mut sync = timed_event("sync", "Sync", 15, 0);
        sync.meeting_links = vec![join_link("https://meet.jit.si/sync")];
        hub.cached_events.push(sync);

        assert_eq!(
            hub.today_slot(now),
            super::TodaySlot::Event {
                event_id: "sync".into(),
                title: "Sync".into(),
                time_label: "15:00–16:00".into(),
                relative_time_label: "in 3 Std.".into(),
                is_running: false,
                platform_label: Some("Jitsi"),
            }
        );
    }

    #[test]
    fn slot_follows_the_active_context() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut personal = timed_event("privat", "Privat", 11, 0);
        personal.source_accounts = vec![AccountId("personal".into())];
        personal.meeting_links = vec![join_link("https://meet.jit.si/privat")];
        let mut work = timed_event("arbeit", "Arbeit", 15, 0);
        work.source_accounts = vec![AccountId("work".into())];
        work.meeting_links = vec![join_link("https://meet.jit.si/arbeit")];
        hub.cached_events.push(personal);
        hub.cached_events.push(work);

        assert_eq!(
            hub.today_slot(now),
            super::TodaySlot::Event {
                event_id: "arbeit".into(),
                title: "Arbeit".into(),
                time_label: "15:00–16:00".into(),
                relative_time_label: "in 5 Std.".into(),
                is_running: false,
                platform_label: Some("Jitsi"),
            }
        );
    }

    #[test]
    fn slot_stays_empty_when_no_joinable_unified_event_remains_today() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 18, 0, 0)
            .single()
            .expect("now");
        let mut ended = timed_event("ended", "Review", 9, 0);
        ended.meeting_links = vec![join_link("https://meet.jit.si/ended")];
        let mut tomorrow = timed_on("morgen", "Morgen", 2026, 6, 16, 9, 0);
        tomorrow.meeting_links = vec![join_link("https://meet.jit.si/morgen")];
        hub.cached_events.push(ended);
        hub.cached_events.push(tomorrow);

        assert_eq!(hub.today_slot(now), super::TodaySlot::Empty);
    }

    #[test]
    fn joining_the_slot_stays_on_today() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut call = timed_event("call", "Call", 11, 0);
        call.meeting_links = vec![join_link("https://meet.jit.si/call")];
        hub.cached_events.push(call);

        hub.join_today_slot(now).expect("join slot");

        assert_eq!(hub.section(), HubSection::Today);
        assert_eq!(
            hub.active_stage().map(|stage| stage.event_id.as_str()),
            Some("call")
        );
    }

    #[test]
    fn ringing_call_outside_the_context_occupies_the_slot_with_answer_and_reject() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut work = timed_event("arbeit", "Arbeit", 15, 0);
        work.source_accounts = vec![AccountId("work".into())];
        work.meeting_links = vec![join_link("https://meet.jit.si/arbeit")];
        hub.cached_events.push(work);

        hub.receive_incoming_call(&AccountId("personal".into()), 10);

        assert_eq!(
            hub.today_slot(now),
            super::TodaySlot::Call {
                account_id: AccountId("personal".into()),
                state: CallState::RingingIncoming,
                label: "Call eingehend · Privat".into(),
                actions: super::super::chats::CallActions {
                    answer: true,
                    reject: true,
                    mute: false,
                    hangup: false,
                },
                stage_line: None,
            }
        );
    }

    #[test]
    fn dialing_call_occupies_the_slot_with_hangup() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut later = timed_event("spaeter", "Später", 15, 0);
        later.meeting_links = vec![join_link("https://meet.jit.si/spaeter")];
        hub.cached_events.push(later);
        hub.cached_conversations.push(direct_chat("ada", "work"));
        hub.note_live_session(AccountId("work".into()), 9222);
        hub.attach_call_provider(Box::new(ReportedCall {
            account_id: AccountId("work".into()),
            state: CallState::Dialing,
        }));

        hub.place_call("ada").expect("dial");

        assert_eq!(
            hub.today_slot(now),
            super::TodaySlot::Call {
                account_id: AccountId("work".into()),
                state: CallState::Dialing,
                label: "Call wählt · Arbeit".into(),
                actions: super::super::chats::CallActions {
                    answer: false,
                    reject: false,
                    mute: false,
                    hangup: true,
                },
                stage_line: None,
            }
        );
    }

    #[test]
    fn connected_call_occupies_the_slot_with_mute_and_hangup() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut later = timed_event("spaeter", "Später", 15, 0);
        later.meeting_links = vec![join_link("https://meet.jit.si/spaeter")];
        hub.cached_events.push(later);
        hub.cached_conversations.push(direct_chat("ada", "work"));
        hub.note_live_session(AccountId("work".into()), 9222);
        hub.attach_call_provider(Box::new(ReportedCall {
            account_id: AccountId("work".into()),
            state: CallState::Connected,
        }));

        hub.place_call("ada").expect("connect");
        hub.set_section(HubSection::Today);

        assert_eq!(
            hub.today_slot(now),
            super::TodaySlot::Call {
                account_id: AccountId("work".into()),
                state: CallState::Connected,
                label: "Call verbunden · Arbeit".into(),
                actions: super::super::chats::CallActions {
                    answer: false,
                    reject: false,
                    mute: true,
                    hangup: true,
                },
                stage_line: None,
            }
        );
    }

    #[test]
    fn meeting_stage_outside_the_context_occupies_the_slot_with_leave() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut personal = timed_event("privat", "Zahnarzt", 9, 0);
        personal.source_accounts = vec![AccountId("personal".into())];
        personal.meeting_links = vec![join_link("https://meet.jit.si/zahnarzt")];
        let mut work = timed_event("arbeit", "Arbeit", 15, 0);
        work.source_accounts = vec![AccountId("work".into())];
        work.meeting_links = vec![join_link("https://meet.jit.si/arbeit")];
        hub.cached_events.push(personal);
        hub.cached_events.push(work);

        hub.join_event_meeting("privat", now.timestamp())
            .expect("join stage");

        assert_eq!(
            hub.today_slot(now),
            super::TodaySlot::Stage(super::TodayStageLine {
                title: "Zahnarzt".into(),
                running: "läuft".into(),
                leave_label: "Verlassen".into(),
                platform_label: "Jitsi",
            })
        );
    }

    #[test]
    fn call_owns_the_slot_and_keeps_the_meeting_stage_as_a_second_line() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut personal = timed_event("privat", "Zahnarzt", 9, 0);
        personal.source_accounts = vec![AccountId("personal".into())];
        personal.meeting_links = vec![join_link("https://meet.jit.si/zahnarzt")];
        let mut work = timed_event("arbeit", "Arbeit", 15, 0);
        work.source_accounts = vec![AccountId("work".into())];
        work.meeting_links = vec![join_link("https://meet.jit.si/arbeit")];
        hub.cached_events.push(personal);
        hub.cached_events.push(work);
        hub.join_event_meeting("privat", now.timestamp())
            .expect("join stage");
        hub.receive_incoming_call(&AccountId("personal".into()), 10);

        assert_eq!(
            hub.today_slot(now),
            super::TodaySlot::Call {
                account_id: AccountId("personal".into()),
                state: CallState::RingingIncoming,
                label: "Call eingehend · Privat".into(),
                actions: super::super::chats::CallActions {
                    answer: true,
                    reject: true,
                    mute: false,
                    hangup: false,
                },
                stage_line: Some(super::TodayStageLine {
                    title: "Zahnarzt".into(),
                    running: "läuft".into(),
                    leave_label: "Verlassen".into(),
                    platform_label: "Jitsi",
                }),
            }
        );
    }

    #[test]
    fn ending_the_call_leaves_the_meeting_stage_in_the_slot() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("work".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("personal".into()),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut personal = timed_event("privat", "Zahnarzt", 9, 0);
        personal.source_accounts = vec![AccountId("personal".into())];
        personal.meeting_links = vec![join_link("https://meet.jit.si/zahnarzt")];
        let mut work = timed_event("arbeit", "Arbeit", 15, 0);
        work.source_accounts = vec![AccountId("work".into())];
        work.meeting_links = vec![join_link("https://meet.jit.si/arbeit")];
        hub.cached_events.push(personal);
        hub.cached_events.push(work);
        hub.join_event_meeting("privat", now.timestamp())
            .expect("join stage");
        hub.receive_incoming_call(&AccountId("personal".into()), 10);
        hub.attach_call_provider(Box::new(ReportedCall {
            account_id: AccountId("personal".into()),
            state: CallState::RingingIncoming,
        }));

        hub.hangup_call(&AccountId("personal".into()))
            .expect("end call");

        assert_eq!(
            hub.today_slot(now),
            super::TodaySlot::Stage(super::TodayStageLine {
                title: "Zahnarzt".into(),
                running: "läuft".into(),
                leave_label: "Verlassen".into(),
                platform_label: "Jitsi",
            })
        );
    }

    #[test]
    fn ending_the_last_session_restores_the_next_unified_event() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("personal".into()),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut personal = timed_event("privat", "Zahnarzt", 9, 0);
        personal.source_accounts = vec![AccountId("personal".into())];
        personal.meeting_links = vec![join_link("https://meet.jit.si/zahnarzt")];
        let mut later = timed_event("spaeter", "Später", 15, 0);
        later.meeting_links = vec![join_link("https://meet.jit.si/spaeter")];
        hub.cached_events.push(personal);
        hub.cached_events.push(later);
        hub.join_event_meeting("privat", now.timestamp())
            .expect("join stage");

        hub.leave_stage().expect("leave stage");

        assert_eq!(
            hub.today_slot(now),
            super::TodaySlot::Event {
                event_id: "spaeter".into(),
                title: "Später".into(),
                time_label: "15:00–16:00".into(),
                relative_time_label: "in 5 Std.".into(),
                is_running: false,
                platform_label: Some("Jitsi"),
            }
        );
    }

    #[test]
    fn activating_the_live_slot_does_not_join_a_meeting() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("personal".into()),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut later = timed_event("spaeter", "Später", 15, 0);
        later.meeting_links = vec![join_link("https://meet.jit.si/spaeter")];
        hub.cached_events.push(later);
        hub.receive_incoming_call(&AccountId("personal".into()), 10);

        let joined = hub.join_today_slot(now);

        assert!(joined.is_err());
        assert!(hub.active_stage().is_none());
        assert_eq!(hub.section(), HubSection::Today);
    }

    #[test]
    fn today_omits_the_reminder_banner() {
        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let event = UnifiedEvent {
            id: "ev-w".into(),
            title: "Standup".into(),
            start_epoch_secs: 20_000,
            end_epoch_secs: 21_800,
            meeting_links: vec![join_link("https://meet.jit.si/standup")],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&event).expect("store event");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        let due = hub.poll_reminders(19_800, 12);

        assert_eq!(due.len(), 1);
        assert_eq!(due[0].event_id, "ev-w");
        assert!(hub.reminder_banner().is_none());
    }

    #[test]
    fn calendar_still_exposes_the_reminder_banner() {
        let mut store = SqliteHubStore::open_in_memory().expect("open store");
        let event = UnifiedEvent {
            id: "ev-w".into(),
            title: "Standup".into(),
            start_epoch_secs: 20_000,
            end_epoch_secs: 21_800,
            meeting_links: vec![join_link("https://meet.jit.si/standup")],
            ..UnifiedEvent::default()
        };
        store.upsert_unified_event(&event).expect("store event");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.poll_reminders(19_800, 12);
        hub.set_section(HubSection::Calendar);

        assert_eq!(
            hub.reminder_banner()
                .map(|reminder| reminder.event_id.as_str()),
            Some("ev-w")
        );
    }

    #[test]
    fn today_omits_the_stage_bar() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut call = timed_event("call", "Standup", 11, 0);
        call.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(call);
        hub.join_event_meeting("call", now.timestamp())
            .expect("join stage");

        assert!(hub.active_stage().is_some());
        assert!(hub.stage_bar().is_none());
    }

    #[test]
    fn today_omits_the_call_banner() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.receive_incoming_call(&AccountId("personal".into()), 10);

        assert!(hub.call_banner().is_some());
        assert!(hub.call_bar().is_none());
    }

    #[test]
    fn calendar_still_exposes_the_call_banner() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.receive_incoming_call(&AccountId("personal".into()), 10);
        hub.set_section(HubSection::Calendar);

        assert!(hub.call_bar().is_some());
    }

    #[test]
    fn calls_section_omits_active_call_banner_while_other_sections_show_it() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let account = AccountId("personal".into());
        hub.apply_call_event(
            account.clone(),
            xbabel_core::CallEvent::State(xbabel_core::CallState::Connected),
        );

        hub.set_section(HubSection::Chats);
        assert!(hub.call_bar().is_some());

        hub.set_section(HubSection::Calls);
        assert!(hub.call_banner().is_some());
        assert!(hub.call_bar().is_none());
    }

    #[test]
    fn today_hides_calendar_view_controls() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        assert!(!hub.shows_calendar_view_controls());
    }

    #[test]
    fn calendar_shows_calendar_view_controls() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Calendar);

        assert!(hub.shows_calendar_view_controls());
    }

    #[test]
    fn today_hides_event_babelfish_actions() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_babelfish_enabled(true).expect("enable babelfish");

        assert!(!hub.event_babelfish_actions_visible());
    }

    #[test]
    fn calendar_shows_event_babelfish_actions_when_enabled() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Calendar);
        hub.set_babelfish_enabled(true).expect("enable babelfish");

        assert!(hub.event_babelfish_actions_visible());
    }

    #[test]
    fn open_window_refreshes_today_when_the_local_day_changes() {
        let noted = NaiveDate::from_ymd_opt(2026, 6, 15).expect("noted day");
        let same_evening = Local
            .with_ymd_and_hms(2026, 6, 15, 23, 59, 30)
            .single()
            .expect("same evening");
        let after_midnight = Local
            .with_ymd_and_hms(2026, 6, 16, 0, 0, 1)
            .single()
            .expect("after midnight");

        assert!(!local_day_changed(noted, same_evening));
        assert!(local_day_changed(noted, after_midnight));
    }

    #[test]
    fn calendar_still_exposes_the_stage_bar() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut call = timed_event("call", "Standup", 11, 0);
        call.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(call);
        hub.join_event_meeting("call", now.timestamp())
            .expect("join stage");
        hub.set_section(HubSection::Calendar);

        assert_eq!(
            hub.stage_bar().map(|stage| stage.event_id.as_str()),
            Some("call")
        );
    }

    #[test]
    fn palette_join_next_meeting_joins_a_later_day_and_switches_to_calendar() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 18, 0, 0)
            .single()
            .expect("now");
        let mut tomorrow = timed_on("morgen", "Morgen", 2026, 6, 16, 9, 0);
        tomorrow.meeting_links = vec![join_link("https://meet.jit.si/morgen")];
        hub.cached_events.push(tomorrow);

        let join_cmd = PaletteItem::Command {
            id: "cmd-join-next",
            label: "Nächstes Meeting beitreten",
            hint: "Smart-Join",
            action: QuickCommand::JoinNextMeeting,
        };
        assert_eq!(
            hub.execute_palette_item(&join_cmd, now.timestamp())
                .expect("join next"),
            PaletteOutcome::JoinedMeeting("morgen".into())
        );
        assert_eq!(hub.section(), HubSection::Calendar);
    }

    fn titles_at(hub: &HubController, now: DateTime<Local>) -> Vec<String> {
        hub.today_agenda(now)
            .into_iter()
            .map(|row| row.title)
            .collect()
    }

    fn timed_on(
        id: &str,
        title: &str,
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
    ) -> UnifiedEvent {
        let start = Local
            .with_ymd_and_hms(year, month, day, hour, minute, 0)
            .single()
            .expect("local start");
        UnifiedEvent {
            id: id.into(),
            title: title.into(),
            start_epoch_secs: start.timestamp(),
            end_epoch_secs: start.timestamp() + 3600,
            ..UnifiedEvent::default()
        }
    }

    fn source(
        id: &str,
        account: &str,
        context: ContextKind,
        color_hex: &str,
    ) -> CalendarSourceConfig {
        CalendarSourceConfig {
            id: id.into(),
            account_id: AccountId(account.into()),
            kind: CalendarSourceKind::IcsFeed,
            context,
            name: id.into(),
            color_hex: color_hex.into(),
            enabled: true,
            writable: false,
            url: String::new(),
            username: None,
        }
    }

    fn push_timed(
        hub: &mut HubController,
        id: &str,
        title: &str,
        at: (i32, u32, u32, u32, u32),
        account: &str,
    ) {
        let (year, month, day, hour, minute) = at;
        let start = Local
            .with_ymd_and_hms(year, month, day, hour, minute, 0)
            .single()
            .expect("local start");
        hub.cached_events.push(UnifiedEvent {
            id: id.into(),
            title: title.into(),
            start_epoch_secs: start.timestamp(),
            end_epoch_secs: start.timestamp() + 3600,
            source_accounts: vec![AccountId(account.into())],
            ..UnifiedEvent::default()
        });
    }

    #[test]
    fn english_meeting_stage_on_today_offers_leave() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut event = timed_event("meet", "Standup", 9, 0);
        event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(event);
        hub.join_event_meeting("meet", now.timestamp())
            .expect("join stage");
        let super::TodaySlot::Stage(line) = hub.today_slot(now) else {
            panic!("MeetingStage slot");
        };
        assert_eq!(line.leave_label, "Leave");
    }

    #[test]
    fn english_meeting_stage_on_today_says_it_is_running() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut event = timed_event("meet", "Standup", 9, 0);
        event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(event);
        hub.join_event_meeting("meet", now.timestamp())
            .expect("join stage");
        let super::TodaySlot::Stage(line) = hub.today_slot(now) else {
            panic!("MeetingStage slot");
        };
        assert_eq!(line.running, "running");
    }

    #[test]
    fn english_unmuted_meeting_stage_offers_mute() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut event = timed_event("meet", "Standup", 9, 0);
        event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(event);
        hub.join_event_meeting("meet", now.timestamp())
            .expect("join stage");
        assert_eq!(hub.meeting_stage_mute_label(), "Mute");
    }

    #[test]
    fn german_unmuted_meeting_stage_offers_stumm() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut event = timed_event("meet", "Standup", 9, 0);
        event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(event);
        hub.join_event_meeting("meet", now.timestamp())
            .expect("join stage");
        assert_eq!(hub.meeting_stage_mute_label(), "Stumm");
    }

    #[test]
    fn english_muted_meeting_stage_offers_unmute() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut event = timed_event("meet", "Standup", 9, 0);
        event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(event);
        hub.join_event_meeting("meet", now.timestamp())
            .expect("join stage");
        hub.toggle_stage_mute().expect("mute");
        assert_eq!(hub.meeting_stage_mute_label(), "Unmute");
    }

    #[test]
    fn german_muted_meeting_stage_offers_ton_an() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut event = timed_event("meet", "Standup", 9, 0);
        event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(event);
        hub.join_event_meeting("meet", now.timestamp())
            .expect("join stage");
        hub.toggle_stage_mute().expect("mute");
        assert_eq!(hub.meeting_stage_mute_label(), "Ton an");
    }

    #[test]
    fn english_meeting_stage_names_an_incoming_call() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.meeting_stage_incoming_call_label(), "Incoming Call");
    }

    #[test]
    fn german_meeting_stage_keeps_the_call_name() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.meeting_stage_incoming_call_label(), "Eingehender Call");
    }

    #[test]
    fn german_meeting_stage_live_badge_stays_live() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.meeting_stage_live_label(), "LIVE");
    }

    #[test]
    fn english_stage_join_without_a_link_names_the_missing_link() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let event = timed_event("meet", "Standup", 9, 0);
        hub.cached_events.push(event);
        let err = hub
            .join_event_meeting("meet", 1_700_000_000)
            .expect_err("no link");
        assert_eq!(err.message, "Event has no recognized meeting link");
    }

    #[test]
    fn english_missing_event_names_the_missing_event() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let err = hub
            .join_event_meeting("missing", 1_700_000_000)
            .expect_err("missing");
        assert_eq!(err.message, "Event 'missing' was not found");
    }

    #[test]
    fn meeting_stage_mute_status_stays_the_device_token() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let mut event = timed_event("meet", "Standup", 9, 0);
        event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(event);
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        hub.join_event_meeting("meet", now.timestamp())
            .expect("join stage");
        assert_eq!(hub.toggle_stage_mute().expect("mute"), "noop");
        hub.set_interface_language(InterfaceLanguage::German)
            .expect("save language");
        assert_eq!(hub.toggle_stage_mute().expect("unmute"), "noop");
    }

    fn timed_event(id: &str, title: &str, hour: u32, minute: u32) -> UnifiedEvent {
        let start = Local
            .with_ymd_and_hms(2026, 6, 15, hour, minute, 0)
            .single()
            .expect("local start");
        UnifiedEvent {
            id: id.into(),
            title: title.into(),
            start_epoch_secs: start.timestamp(),
            end_epoch_secs: start.timestamp() + 3600,
            ..UnifiedEvent::default()
        }
    }

    struct ReportedCall {
        account_id: AccountId,
        state: CallState,
    }

    impl CallProvider for ReportedCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn call_state(&self) -> Option<CallState> {
            Some(self.state)
        }
        fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }
        fn answer(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn reject(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn hangup(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    fn direct_chat(id: &str, account: &str) -> ConversationSummary {
        ConversationSummary {
            id: id.into(),
            account_id: AccountId(account.into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: id.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }
    }

    fn join_link(url: &str) -> MeetingLink {
        MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: url.into(),
        }
    }

    fn all_day_event(id: &str, title: &str) -> UnifiedEvent {
        UnifiedEvent {
            id: id.into(),
            title: title.into(),
            all_day_date: Some("2026-06-15".into()),
            ..UnifiedEvent::default()
        }
    }

    #[test]
    fn today_drafts_preview_lists_pending_drafts_and_jumps_to_drafts_section() {
        use xbabel_core::{DraftProposal, DraftProposalKind};
        use xbabel_store::DraftStore;

        let mut store = SqliteHubStore::open_in_memory().expect("store");
        let empty_hub = HubController::boot(
            HubConfig::default(),
            Box::new(SqliteHubStore::open_in_memory().expect("empty store")),
        )
        .expect("boot");
        assert_eq!(empty_hub.today_drafts_preview(), None);

        store
            .create_draft(&DraftProposal {
                id: "draft-today-1".into(),
                kind: DraftProposalKind::ChatReply,
                context_id: ContextKind::Work,
                account_id: AccountId("teams:org:1".into()),
                conversation_id: Some("19:mara".into()),
                body: "Passt, ich schaue mir den PR gleich an.".into(),
                event_id: None,
                title: None,
                start_epoch_secs: None,
                end_epoch_secs: None,
                description: None,
                location: None,
            })
            .expect("create draft");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let preview = hub.today_drafts_preview().expect("today drafts preview");
        assert_eq!(preview.total_count, 1);
        assert_eq!(preview.heading, "Babelfish Entwürfe");
        assert_eq!(preview.open_label, "Entwürfe öffnen");
        assert_eq!(preview.items.len(), 1);
        assert_eq!(preview.items[0].draft_id, "draft-today-1");
        assert_eq!(
            preview.items[0].summary,
            "Passt, ich schaue mir den PR gleich an."
        );

        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(hub.today_drafts_preview(), None);

        hub.set_context_filter(ContextFilter::Work);
        hub.open_today_drafts();
        assert_eq!(hub.section(), HubSection::Drafts);
    }

    #[test]
    fn german_today_header_formats_date_counts_and_quick_action() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 12, 6, 9, 0, 0)
            .single()
            .expect("now");
        hub.cached_events
            .push(timed_on("standup", "Standup", 2026, 12, 6, 9, 30));
        hub.cached_events
            .push(timed_on("review", "Review", 2026, 12, 6, 14, 0));
        hub.cached_events
            .push(timed_on("tomorrow", "Morgen", 2026, 12, 7, 10, 0));
        hub.cached_conversations.push(ConversationSummary {
            id: "chat-1".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Mara".into(),
            unread_count: 2,
            latest_line: "Hallo".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.cached_conversations.push(ConversationSummary {
            id: "chat-2".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "Team".into(),
            unread_count: 3,
            latest_line: "Update".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });

        let header = hub.today_header(now);
        assert_eq!(header.title, "Heute");
        assert_eq!(header.date_label, "Sonntag, 6. Dezember");
        assert_eq!(header.agenda_count, 2);
        assert_eq!(header.unread_total, 5);
        assert_eq!(header.agenda_summary, "2 Termine");
        assert_eq!(header.unread_summary, "5 ungelesen");
        assert_eq!(header.new_event_label, "+ Termin");
    }

    #[test]
    fn english_today_header_formats_date_counts_and_quick_action() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let now = Local
            .with_ymd_and_hms(2026, 12, 6, 9, 0, 0)
            .single()
            .expect("now");
        hub.cached_events
            .push(timed_on("standup", "Standup", 2026, 12, 6, 9, 30));
        hub.cached_conversations.push(ConversationSummary {
            id: "chat-1".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Mara".into(),
            unread_count: 1,
            latest_line: "Hello".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });

        let header = hub.today_header(now);
        assert_eq!(header.title, "Today");
        assert_eq!(header.date_label, "Sunday, December 6");
        assert_eq!(header.agenda_count, 1);
        assert_eq!(header.unread_total, 1);
        assert_eq!(header.agenda_summary, "1 event");
        assert_eq!(header.unread_summary, "1 unread");
        assert_eq!(header.new_event_label, "+ Event");
    }

    #[test]
    fn today_slot_formats_upcoming_event_countdown_in_german() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 5, 0)
            .single()
            .expect("now");
        let mut standup = timed_event("standup", "Standup", 10, 30);
        standup.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(standup);

        match hub.today_slot(now) {
            super::TodaySlot::Event {
                relative_time_label,
                is_running,
                platform_label,
                ..
            } => {
                assert_eq!(relative_time_label, "in 25 Min.");
                assert!(!is_running);
                assert_eq!(platform_label, Some("Jitsi"));
            }
            other => panic!("expected event slot, got {other:?}"),
        }
    }

    #[test]
    fn today_slot_formats_running_event_remaining_time_in_german() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 15, 0)
            .single()
            .expect("now");
        let mut standup = timed_event("standup", "Standup", 10, 0);
        standup.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(standup);

        match hub.today_slot(now) {
            super::TodaySlot::Event {
                relative_time_label,
                is_running,
                ..
            } => {
                assert_eq!(relative_time_label, "Läuft · noch 45 Min.");
                assert!(is_running);
            }
            other => panic!("expected running event slot, got {other:?}"),
        }
    }

    #[test]
    fn today_slot_formats_upcoming_event_in_hours_and_minutes_in_english() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 9, 10, 0)
            .single()
            .expect("now");
        let mut review = timed_event("review", "Review", 10, 30);
        review.meeting_links = vec![join_link("https://meet.jit.si/review")];
        hub.cached_events.push(review);

        match hub.today_slot(now) {
            super::TodaySlot::Event {
                relative_time_label,
                is_running,
                ..
            } => {
                assert_eq!(relative_time_label, "in 1 h 20 min");
                assert!(!is_running);
            }
            other => panic!("expected upcoming event slot, got {other:?}"),
        }
    }

    #[test]
    fn today_slot_formats_running_event_under_one_minute_in_english() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 59, 30)
            .single()
            .expect("now");
        let mut standup = timed_event("standup", "Standup", 10, 0);
        standup.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(standup);

        match hub.today_slot(now) {
            super::TodaySlot::Event {
                relative_time_label,
                is_running,
                ..
            } => {
                assert_eq!(relative_time_label, "Running · < 1 min left");
                assert!(is_running);
            }
            other => panic!("expected running event slot, got {other:?}"),
        }
    }

    #[test]
    fn today_slot_stage_carries_meeting_platform_label() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
            .single()
            .expect("now");
        let mut event = timed_event("meet", "Standup", 9, 0);
        event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(event);
        hub.join_event_meeting("meet", now.timestamp())
            .expect("join stage");

        match hub.today_slot(now) {
            super::TodaySlot::Stage(line) => {
                assert_eq!(line.platform_label, "Jitsi");
            }
            other => panic!("expected stage slot, got {other:?}"),
        }
    }

    #[test]
    fn today_agenda_classifies_past_now_and_upcoming_events() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 10, 30, 0)
            .single()
            .expect("now");
        hub.cached_events.push(timed_event("past", "Retro", 8, 0));
        hub.cached_events
            .push(timed_event("running", "Standup", 10, 0));
        hub.cached_events
            .push(timed_event("future", "Planning", 14, 0));

        let rows = hub.today_agenda(now);
        let timings: Vec<(&str, super::TodayEventTiming)> = rows
            .iter()
            .map(|row| (row.event_id.as_str(), row.timing))
            .collect();
        assert_eq!(
            timings,
            vec![
                ("past", super::TodayEventTiming::Past),
                ("running", super::TodayEventTiming::Now),
                ("future", super::TodayEventTiming::Upcoming),
            ]
        );
    }

    #[test]
    fn today_agenda_carries_meeting_platform_label_for_joinable_events() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local
            .with_ymd_and_hms(2026, 6, 15, 9, 0, 0)
            .single()
            .expect("now");
        let mut standup = timed_event("standup", "Standup", 10, 0);
        standup.meeting_links = vec![join_link("https://meet.jit.si/standup")];
        hub.cached_events.push(standup);
        hub.cached_events.push(timed_event("lunch", "Lunch", 12, 0));

        let rows = hub.today_agenda(now);
        let platforms: Vec<(&str, Option<&str>)> = rows
            .iter()
            .map(|row| (row.event_id.as_str(), row.platform_label))
            .collect();
        assert_eq!(platforms, vec![("standup", Some("Jitsi")), ("lunch", None)]);
    }

    #[test]
    fn today_unread_column_sums_total_unread_across_all_visible_conversations() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(hub.today_unread_column().total_unread, 0);

        for (idx, count) in [2u32, 3, 1, 4, 2, 5].into_iter().enumerate() {
            hub.cached_conversations.push(ConversationSummary {
                id: format!("chat-{idx}"),
                account_id: AccountId("work".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: format!("Person {idx}"),
                unread_count: count,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            });
        }

        let column = hub.today_unread_column();
        assert_eq!(column.rows.len(), 5);
        assert_eq!(column.total_unread, 17);
    }

    #[test]
    fn today_unread_row_derives_monogram_initials_from_title() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_conversations.push(ConversationSummary {
            id: "chat-ada".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 1,
            latest_line: "Ready".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.cached_conversations.push(ConversationSummary {
            id: "chat-design".into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "Design".into(),
            unread_count: 2,
            latest_line: "Mockup".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });

        let rows = hub.today_unread_column().rows;
        let initials: Vec<(&str, &str)> = rows
            .iter()
            .map(|row| (row.title.as_str(), row.initials.as_str()))
            .collect();
        assert_eq!(initials, vec![("Ada Lovelace", "AL"), ("Design", "DE")]);
    }

    #[test]
    fn today_unread_row_exposes_provider_badge_and_micro_icon_from_account() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("teams".into()),
                    display_name: "Teams".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("slack".into()),
                    display_name: "Slack".into(),
                    provider: ProviderKind::Slack,
                    context: ContextKind::Work,
                },
            ],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_conversations.push(ConversationSummary {
            id: "chat-ada".into(),
            account_id: AccountId("teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 1,
            latest_line: "Ping".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.cached_conversations.push(ConversationSummary {
            id: "chat-ops".into(),
            account_id: AccountId("slack".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "Ops".into(),
            unread_count: 3,
            latest_line: "Deploy".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });

        let rows = hub.today_unread_column().rows;
        let badges: Vec<(&str, &str, crate::surface::SurfaceColor)> = rows
            .iter()
            .map(|row| {
                (
                    row.title.as_str(),
                    row.provider_badge,
                    row.provider_micro_icon.accent,
                )
            })
            .collect();
        assert_eq!(
            badges,
            vec![
                (
                    "Ada Lovelace",
                    "T",
                    crate::surface::SurfaceColor::Opaque(0x8C_9B_F0),
                ),
                ("Ops", "S", crate::surface::SurfaceColor::Opaque(0xD9_8A_A8),),
            ]
        );
    }

    #[test]
    fn adding_a_today_quick_link_persists_and_lists_it() {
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

        let added = hub
            .add_today_quick_link("  Forgejo  ", "  https://git.example.lan/repos  ")
            .expect("add quick link");

        assert_eq!(added.label, "Forgejo");
        assert_eq!(added.url, "https://git.example.lan/repos");
        assert_eq!(added.host, "git.example.lan");
        assert_eq!(added.initials, "GI");
        assert_eq!(hub.today_quick_links(), vec![added.clone()]);

        let reloaded = xbabel_store::load_config(&config_path).expect("reload config");
        assert_eq!(reloaded.quick_links.len(), 1);
        assert_eq!(reloaded.quick_links[0].id, added.id);
        assert_eq!(reloaded.quick_links[0].label, "Forgejo");
        assert_eq!(reloaded.quick_links[0].url, "https://git.example.lan/repos");
    }

    #[test]
    fn today_quick_links_filters_by_active_context() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        hub.set_context_filter(ContextFilter::All);
        hub.add_today_quick_link("Docs", "https://docs.rs")
            .expect("add shared");

        hub.set_context_filter(ContextFilter::Work);
        hub.add_today_quick_link("Jira", "https://jira.example.com")
            .expect("add work");

        hub.set_context_filter(ContextFilter::Personal);
        hub.add_today_quick_link("News", "https://srf.ch")
            .expect("add personal");

        let personal_labels: Vec<String> = hub
            .today_quick_links()
            .into_iter()
            .map(|r| r.label)
            .collect();
        assert_eq!(personal_labels, vec!["Docs", "News"]);

        hub.set_context_filter(ContextFilter::Work);
        let work_labels: Vec<String> = hub
            .today_quick_links()
            .into_iter()
            .map(|r| r.label)
            .collect();
        assert_eq!(work_labels, vec!["Docs", "Jira"]);

        hub.set_context_filter(ContextFilter::All);
        let all_labels: Vec<String> = hub
            .today_quick_links()
            .into_iter()
            .map(|r| r.label)
            .collect();
        assert_eq!(all_labels, vec!["Docs", "Jira", "News"]);
    }

    #[test]
    fn adding_a_quick_link_normalizes_bare_host_and_falls_back_label() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        let row = hub
            .add_today_quick_link("   ", "docs.rs/gpui")
            .expect("add bare host");
        assert_eq!(row.url, "https://docs.rs/gpui");
        assert_eq!(row.host, "docs.rs");
        assert_eq!(row.label, "docs.rs");
        assert_eq!(row.initials, "DO");
    }

    #[test]
    fn adding_a_quick_link_rejects_empty_and_non_http_schemes() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        assert!(hub.add_today_quick_link("Empty", "   ").is_err());
        assert!(
            hub.add_today_quick_link("XSS", "javascript:alert(1)")
                .is_err()
        );
        assert!(
            hub.add_today_quick_link("File", "file:///etc/passwd")
                .is_err()
        );
        assert!(
            hub.add_today_quick_link("FTP", "ftp://files.example.com")
                .is_err()
        );
        assert!(hub.today_quick_links().is_empty());
    }

    #[test]
    fn removing_a_today_quick_link_deletes_and_persists() {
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

        let first = hub
            .add_today_quick_link("Docs", "https://docs.rs")
            .expect("add first");
        let second = hub
            .add_today_quick_link("Git", "https://git.example.lan")
            .expect("add second");

        assert!(hub.remove_today_quick_link(&first.id).expect("remove"));
        assert!(!hub.remove_today_quick_link("missing-id").expect("missing"));
        assert_eq!(hub.today_quick_links(), vec![second.clone()]);

        let reloaded = xbabel_store::load_config(&config_path).expect("reload config");
        assert_eq!(reloaded.quick_links.len(), 1);
        assert_eq!(reloaded.quick_links[0].id, second.id);
    }

    #[test]
    fn today_quick_link_url_resolves_saved_link_for_opening() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        let added = hub
            .add_today_quick_link("Docs", "docs.rs")
            .expect("add link");
        assert_eq!(
            hub.today_quick_link_url(&added.id).as_deref(),
            Some("https://docs.rs")
        );
        assert_eq!(hub.today_quick_link_url("unknown-id"), None);
    }

    #[test]
    fn today_quick_links_labels_are_localized_without_eszett() {
        let store = SqliteHubStore::open_in_memory().expect("open store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        hub.resolve_interface_language("de-CH");
        let de = [
            hub.today_quick_links_heading(),
            hub.today_quick_links_add_label(),
            hub.today_quick_links_label_placeholder(),
            hub.today_quick_links_url_placeholder(),
            hub.today_quick_links_save_label(),
            hub.today_quick_links_remove_label(),
            hub.today_quick_links_empty(),
        ];
        assert_eq!(de[1], "Link hinzufügen");
        assert_eq!(de[4], "Speichern");
        assert!(de.iter().all(|s| !s.contains('ß')));

        hub.resolve_interface_language("en");
        assert_eq!(hub.today_quick_links_heading(), "Quick Links");
        assert_eq!(hub.today_quick_links_add_label(), "Add link");
        assert_eq!(hub.today_quick_links_save_label(), "Save");
        assert_eq!(hub.today_quick_links_remove_label(), "Remove link");
    }
}
