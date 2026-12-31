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
    pub account_id: AccountId,
    pub conversation_id: String,
    pub title: String,
    pub initials: String,
    pub image: Option<String>,
    pub provider_badge: &'static str,
    pub provider_micro_icon: crate::surface::ProviderMicroIcon,
    pub account_badge: String,
    pub unread_count: u32,
    pub latest_line: String,
    /// Direct **Participant** email under the title, when the summary carries one.
    pub direct_participant_email: Option<String>,
    /// Direct / Group / **MeetingChat** / **Channel** mark on the reply-needed row.
    pub kind: ConversationKind,
    pub context: ContextKind,
}

impl TodayUnreadRow {
    /// The quiet third line of a reply-needed row: the **Account**, then the email of a Direct.
    pub fn account_line(&self) -> String {
        match self.direct_participant_email.as_deref() {
            Some(email) => format!("{} · {email}", self.account_badge),
            None => self.account_badge.clone(),
        }
    }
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
        let unread_total = self.today_unread_column().total_unread;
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
        if let Some(banner) = self.call.call_banner.as_ref().filter(|banner| {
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

    /// The call banner. **Today** first glance omits it so the slot is the only Call control set.
    /// A focused stream opened from **Today** keeps the banner over that stream.
    /// **Calls** omits it during an active Call so the cockpit is the only Call control set.
    pub fn call_bar(&self) -> Option<&CallBanner> {
        let suppressed_on_calls = self.section == HubSection::Calls
            && self.call.call_banner.as_ref().is_some_and(|banner| {
                matches!(
                    banner.state,
                    xbabel_core::CallState::Dialing | xbabel_core::CallState::Connected
                )
            });
        let today_first_glance =
            self.section == HubSection::Today && !self.today_companion_visible();
        if today_first_glance || suppressed_on_calls {
            None
        } else {
            self.call.call_banner.as_ref()
        }
    }

    /// Surface the incoming **Call** banner sits over. Hangup returns there.
    pub fn call_banner_surface(&self) -> Option<HubSection> {
        self.call.call_banner.as_ref()?;
        Some(self.call_return_section.unwrap_or(self.section))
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
        let visible = self.visible_conversations();
        let unread = self.stream.unread_conversations(visible);
        // A row its Provider does not name stays off Today, also when the Provider cannot tell.
        let unread: Vec<_> = unread
            .into_iter()
            .filter(|chat| match chat.kind {
                ConversationKind::Group | ConversationKind::MeetingChat => self
                    .today_provider_mention_or_reply
                    .contains(&(chat.account_id.clone(), chat.id.clone())),
                ConversationKind::Bot => false,
                _ => true,
            })
            .collect();
        let mut rows: Vec<TodayUnreadRow> = unread
            .into_iter()
            .map(|chat| {
                let provider = self.provider_of_account(&chat.account_id);
                let provider_micro_icon = crate::surface::provider_micro_icon(&provider);
                let title = self.conversation_row_title(chat);
                TodayUnreadRow {
                    account_id: chat.account_id.clone(),
                    conversation_id: chat.id.clone(),
                    initials: crate::surface::monogram(&title),
                    title,
                    image: self.resolve_conversation_image(chat),
                    provider_badge: provider_micro_icon.code,
                    provider_micro_icon,
                    account_badge: self.account_display_name(&chat.account_id),
                    unread_count: chat.unread_count,
                    latest_line: self.latest_line_shown(&chat.latest_line).to_owned(),
                    direct_participant_email: Self::direct_participant_email_line(chat),
                    kind: chat.kind,
                    context: chat.context,
                }
            })
            .collect();
        for channel in self.visible_channels() {
            if channel.unread_count == 0 {
                continue;
            }
            if !self
                .today_provider_mention_or_reply
                .contains(&(channel.account_id.clone(), channel.id.clone()))
            {
                continue;
            }
            let provider = self.provider_of_account(&channel.account_id);
            let provider_micro_icon = crate::surface::provider_micro_icon(&provider);
            let title = channel.title.clone();
            rows.push(TodayUnreadRow {
                account_id: channel.account_id.clone(),
                conversation_id: channel.id.clone(),
                initials: crate::surface::monogram(&title),
                title,
                image: self.resolve_channel_image(channel),
                provider_badge: provider_micro_icon.code,
                provider_micro_icon,
                account_badge: self.account_display_name(&channel.account_id),
                unread_count: channel.unread_count,
                latest_line: self.latest_line_shown(&channel.latest_line).to_owned(),
                direct_participant_email: None,
                kind: ConversationKind::Channel,
                context: self.context_of_account(&channel.account_id),
            });
        }
        rows.sort_by(|left, right| {
            let left_at = self.conversation_activity_on(&left.account_id, &left.conversation_id);
            let right_at = self.conversation_activity_on(&right.account_id, &right.conversation_id);
            right_at
                .cmp(&left_at)
                .then_with(|| left.title.cmp(&right.title))
        });
        let total_unread = rows.iter().map(|row| row.unread_count).sum();
        TodayUnreadColumn {
            rows,
            total_unread,
            show_all_chats: false,
        }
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

    /// Open a **Today** **DraftProposal** line into the focused stream.
    pub fn open_today_draft_line(&mut self, draft_id: &str) -> Result<(), StoreError> {
        let draft = self
            .list_drafts_for_active_context()?
            .into_iter()
            .find(|draft| draft.id == draft_id)
            .ok_or_else(|| StoreError::new(format!("Draft not found: {draft_id}")))?;
        match draft.kind {
            xbabel_core::DraftProposalKind::ChatReply => {
                let conversation_id = draft
                    .conversation_id
                    .as_deref()
                    .ok_or_else(|| StoreError::new(self.drafts_conversation_missing()))?;
                self.open_today_unread(&draft.account_id, conversation_id)
                    .map_err(|_| StoreError::new(self.drafts_conversation_missing()))?;
                self.composer_prefill = Some(ComposerPrefill {
                    conversation_id: draft.conversation_id.clone(),
                    body: draft.body.clone(),
                });
                Ok(())
            }
            xbabel_core::DraftProposalKind::CalendarCreate
            | xbabel_core::DraftProposalKind::CalendarUpdate => {
                let start = draft.start_epoch_secs.unwrap_or(0);
                let end = draft.end_epoch_secs.unwrap_or(start + 3_600);
                self.event_editor_prefill = Some(EventEditorPrefill {
                    event_id: draft.event_id.clone(),
                    title: draft.title.clone().unwrap_or_default(),
                    start_epoch_secs: start,
                    end_epoch_secs: end,
                    description: draft.description.clone(),
                    location: draft.location.clone(),
                    attendee_email: None,
                });
                self.composer_prefill = None;
                self.set_section(HubSection::Calendar);
                Ok(())
            }
        }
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

    /// Direct / Group / **MeetingChat** / **Channel** mark on a **Today** reply-needed row.
    pub fn today_reply_needed_kind_mark(&self, kind: ConversationKind) -> &'static str {
        match (self.interface_language, kind) {
            (InterfaceLanguage::German, ConversationKind::Direct) => "Direkt",
            (InterfaceLanguage::English, ConversationKind::Direct) => "Direct",
            (InterfaceLanguage::German, ConversationKind::Group) => "Gruppe",
            (InterfaceLanguage::English, ConversationKind::Group) => "Group",
            (_, ConversationKind::Bot) => "Bot",
            (InterfaceLanguage::German, ConversationKind::Channel) => "Kanal",
            (InterfaceLanguage::English, ConversationKind::Channel) => "Channel",
            (_, ConversationKind::MeetingChat) => self.meeting_chat_label(),
        }
    }

    /// What the last list refresh of `account_id` named: an unread mention of the user or reply to
    /// them. **Today** shows the row while it is unread itself.
    pub(super) fn note_mentioned_rows(&mut self, account_id: &AccountId, rows: Vec<String>) {
        self.today_provider_mention_or_reply
            .retain(|(account, _)| account != account_id);
        let rows = rows.into_iter().map(|id| (account_id.clone(), id));
        self.today_provider_mention_or_reply.extend(rows);
    }

    /// Test fixture: set the **Provider** mention or reply-to-the-user flag for one row.
    #[cfg(test)]
    pub fn fixture_today_provider_mention_or_reply(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) {
        self.today_provider_mention_or_reply
            .insert((account_id.clone(), conversation_id.to_owned()));
    }

    pub fn open_today_unread(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> Result<(), ProviderError> {
        let channel = self
            .cached_channels
            .iter()
            .any(|channel| channel.id == conversation_id && &channel.account_id == account_id);
        if channel {
            self.open_account_channel(account_id, conversation_id)?;
        } else {
            self.open_account_conversation(account_id, conversation_id)?;
        }
        if let Some(owner) = self.open_row_owner(conversation_id) {
            self.stream.set_icon(owner);
        }
        self.stream.set_from_today(true);
        self.context_inspector_open = false;
        Ok(())
    }

    /// A desktop chat notice click opens the same focused stream as the **Today** row.
    pub fn open_desktop_chat_notice(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> Result<(), ProviderError> {
        self.set_section(HubSection::Today);
        self.open_today_unread(account_id, conversation_id)
    }

    /// A reminder notice click opens **Today** and that **UnifiedEvent**.
    pub fn open_desktop_reminder_notice(&mut self, event_id: &str) {
        self.set_section(HubSection::Today);
        self.select_event(event_id);
    }

    /// A **Call** notice click leaves the open section. The ring stays a banner.
    pub fn open_desktop_call_notice(&mut self) {}

    /// A stream opened from **Today** does not keep a browse list beside it.
    pub fn today_browse_list_beside_stream(&self) -> bool {
        !self.today_companion_visible()
    }

    /// Companion stays beside a stream opened from **Today**.
    pub fn today_companion_visible(&self) -> bool {
        self.section == HubSection::Today
            && self.open_thread.is_some()
            && self.stream.opened_from_today()
    }

    /// Remaining reply-needed rows on the **Today** companion.
    pub fn today_companion_reply_rows(&self) -> Vec<TodayUnreadRow> {
        self.today_unread_column().rows
    }

    /// «Zur Agenda» returns Today to the agenda.
    pub fn clear_today_selection(&mut self) {
        self.selected_event_id = None;
    }

    /// Esc on Today. A closed palette clears the selection; an open one does not.
    /// A stream opened from **Today** returns to **Today**.
    /// A stream opened on a browse list returns to that list first.
    /// Returns whether the **Hub** handled Esc, so the shell can leave the key for a child.
    pub fn on_today_escape(&mut self, palette_open: bool) -> bool {
        if palette_open {
            return false;
        }
        if self.neuer_chat_card_open() {
            return false;
        }
        if self.today_companion_visible() {
            self.close_thread();
            self.stream.set_from_today(false);
            self.stream.set_icon(HubSection::Today);
            self.clear_today_selection();
            return true;
        }
        if matches!(
            self.section,
            HubSection::Chats | HubSection::Groups | HubSection::Channels
        ) && self.open_thread.is_some()
        {
            self.close_thread();
            return true;
        }
        if self.section == HubSection::Today {
            self.clear_today_selection();
            return true;
        }
        false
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
#[path = "today_tests/mod.rs"]
mod tests;
