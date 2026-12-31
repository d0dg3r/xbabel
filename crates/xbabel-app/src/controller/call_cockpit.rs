use super::*;
use chrono::{NaiveDateTime, NaiveTime};
use xbabel_core::{
    CockpitSlot, CompanionWidget, MailAttachmentMeta, MailMessage, Participant, PersonId,
    UnifiedEvent, normalize_email,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CockpitMailItem {
    pub message: MailMessage,
    pub display_subject: String,
    pub expanded: bool,
    pub body: Option<String>,
    pub attachments: Vec<MailAttachmentMeta>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CockpitParticipantChip {
    pub id: String,
    pub display_name: String,
    /// «Extern», «Gast» or «Nicht verifiziert», drawn apart from the name.
    pub origin_mark: Option<&'static str>,
    pub email: Option<String>,
    pub image: Option<String>,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CockpitMailsViewModel {
    pub participant_chips: Vec<CockpitParticipantChip>,
    pub active_participant: Option<Participant>,
    #[cfg_attr(not(test), allow(dead_code))]
    pub person_id: Option<PersonId>,
    pub email: Option<String>,
    pub missing_identity_notice: Option<String>,
    pub empty_notice: Option<String>,
    pub items: Vec<CockpitMailItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CockpitFreeSlot {
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CockpitKalenderViewModel {
    pub participant_chips: Vec<CockpitParticipantChip>,
    pub active_participant: Option<Participant>,
    pub shared_events: Vec<UnifiedEvent>,
    pub free_slots: Vec<CockpitFreeSlot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CockpitWidgetPill {
    pub widget: CompanionWidget,
    pub label: String,
    #[cfg_attr(not(test), allow(dead_code))]
    pub unread_count: u32,
    pub open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CockpitStageGeometry {
    #[cfg_attr(not(test), allow(dead_code))]
    pub media_full_height: bool,
    #[cfg_attr(not(test), allow(dead_code))]
    pub media_full_width: bool,
    #[cfg_attr(not(test), allow(dead_code))]
    pub media_full_stage: bool,
    pub has_right_column: bool,
    /// Exactly one right-column widget is open: that panel fills the freed height.
    pub right_widget_fills: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CockpitSlotButton {
    pub slot: CockpitSlot,
    pub label: &'static str,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CockpitWidgetPanel {
    pub widget: CompanionWidget,
    pub slot: CockpitSlot,
    pub title: String,
    pub collapse_label: &'static str,
    pub slot_buttons: [CockpitSlotButton; 3],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallCockpitViewModel {
    pub pills: [CockpitWidgetPill; 3],
    pub reset_label: &'static str,
    pub bottom: Option<CockpitWidgetPanel>,
    pub right_top: Option<CockpitWidgetPanel>,
    pub right_bottom: Option<CockpitWidgetPanel>,
    pub geometry: CockpitStageGeometry,
    #[cfg_attr(not(test), allow(dead_code))]
    pub chat_conversation_id: Option<String>,
}

impl HubController {
    pub fn active_call_account(&self) -> Option<&AccountId> {
        self.call.call_video_account.as_ref().or_else(|| {
            self.call
                .call_banner
                .as_ref()
                .filter(|banner| matches!(banner.state, CallState::Dialing | CallState::Connected))
                .map(|banner| &banner.account_id)
        })
    }

    pub fn call_cockpit_view(&self) -> CallCockpitViewModel {
        let layout = self.shown_cockpit_layout();
        let open_in_slot = |slot: CockpitSlot| {
            [
                CompanionWidget::Chat,
                CompanionWidget::Mails,
                CompanionWidget::Kalender,
            ]
            .into_iter()
            .find(|&widget| {
                let placement = layout.placement(widget);
                placement.open && placement.slot == slot
            })
            .map(|widget| CockpitWidgetPanel {
                widget,
                slot,
                title: self.cockpit_widget_title(widget),
                collapse_label: match self.interface_language {
                    InterfaceLanguage::German => "Schliessen",
                    InterfaceLanguage::English => "Close",
                },
                slot_buttons: [
                    CockpitSlotButton {
                        slot: CockpitSlot::Bottom,
                        label: "Unten",
                        active: slot == CockpitSlot::Bottom,
                    },
                    CockpitSlotButton {
                        slot: CockpitSlot::RightTop,
                        label: "Rechts ↑",
                        active: slot == CockpitSlot::RightTop,
                    },
                    CockpitSlotButton {
                        slot: CockpitSlot::RightBottom,
                        label: "Rechts ↓",
                        active: slot == CockpitSlot::RightBottom,
                    },
                ],
            })
        };

        let bottom = open_in_slot(CockpitSlot::Bottom);
        let right_top = open_in_slot(CockpitSlot::RightTop);
        let right_bottom = open_in_slot(CockpitSlot::RightBottom);
        let media_full_height = bottom.is_none();
        let has_right_column = right_top.is_some() || right_bottom.is_some();
        let right_widget_fills = right_top.is_some() ^ right_bottom.is_some();
        let media_full_width = !has_right_column;
        let media_full_stage = media_full_height && media_full_width;

        let make_pill = |widget: CompanionWidget, base: &'static str| {
            let open = layout.placement(widget).open;
            let unread_count = if widget == CompanionWidget::Chat {
                self.call.call_chat_unread_count
            } else {
                0
            };
            let label = if unread_count > 0 {
                format!("{base} ({unread_count})")
            } else {
                base.to_string()
            };
            CockpitWidgetPill {
                widget,
                label,
                unread_count,
                open,
            }
        };

        CallCockpitViewModel {
            pills: [
                make_pill(CompanionWidget::Chat, "Chat"),
                make_pill(CompanionWidget::Mails, "Mails"),
                make_pill(
                    CompanionWidget::Kalender,
                    self.call_cockpit_calendar_label(),
                ),
            ],
            reset_label: "Reset",
            bottom,
            right_top,
            right_bottom,
            geometry: CockpitStageGeometry {
                media_full_height,
                media_full_width,
                media_full_stage,
                has_right_column,
                right_widget_fills,
            },
            chat_conversation_id: self.call.active_call_conversation_id.clone(),
        }
    }

    pub fn set_cockpit_widget_open(
        &mut self,
        widget: CompanionWidget,
        open: bool,
    ) -> Result<(), StoreError> {
        self.adopt_shown_cockpit_layout();
        self.config.call_cockpit.placement_mut(widget).open = open;
        if widget == CompanionWidget::Chat && open {
            self.clear_active_call_chat_unread();
        }
        self.persist_config()
    }

    /// The widget layout the cockpit shows: the stored one, plus a widget a screen state
    /// docked for the picture only.
    fn shown_cockpit_layout(&self) -> xbabel_core::CallCockpitLayout {
        let mut layout = self.config.call_cockpit.clone();
        if let Some(widget) = self.screen_state_docked {
            layout.placement_mut(widget).open = true;
        }
        layout
    }

    /// A widget click acts on the layout the user sees, so a widget a screen state docked
    /// becomes part of the stored layout that the click then saves.
    fn adopt_shown_cockpit_layout(&mut self) {
        self.config.call_cockpit = self.shown_cockpit_layout();
        self.screen_state_docked = None;
    }

    pub fn toggle_cockpit_widget(&mut self, widget: CompanionWidget) -> Result<bool, StoreError> {
        let next = !self.shown_cockpit_layout().placement(widget).open;
        self.set_cockpit_widget_open(widget, next)?;
        Ok(next)
    }

    pub fn move_cockpit_widget(
        &mut self,
        widget: CompanionWidget,
        target_slot: CockpitSlot,
    ) -> Result<(), StoreError> {
        self.adopt_shown_cockpit_layout();
        self.config.call_cockpit.move_widget(widget, target_slot);
        if widget == CompanionWidget::Chat {
            self.clear_active_call_chat_unread();
        }
        self.persist_config()
    }

    pub fn reset_cockpit_layout(&mut self) -> Result<(), StoreError> {
        self.screen_state_docked = None;
        self.config.call_cockpit = xbabel_core::CallCockpitLayout::default();
        self.clear_active_call_chat_unread();
        self.persist_config()
    }

    pub fn call_cockpit_create_event_with_person_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Termin mit Person erstellen",
            InterfaceLanguage::English => "Create event with person",
        }
    }

    pub fn call_cockpit_pick_slot_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Wählen",
            InterfaceLanguage::English => "Pick",
        }
    }

    pub fn call_cockpit_free_slots_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Eigene freie Slots",
            InterfaceLanguage::English => "Your free slots",
        }
    }

    pub fn call_cockpit_no_mails_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Keine Mails im Cache.",
            InterfaceLanguage::English => "No Mails in cache.",
        }
    }

    pub fn call_cockpit_no_shared_events_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Keine gemeinsamen Termine.",
            InterfaceLanguage::English => "No shared events.",
        }
    }

    pub fn call_cockpit_attachments_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Anhänge",
            InterfaceLanguage::English => "Attachments",
        }
    }

    pub fn calendar_attendee_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Teilnehmer-E-Mail (optional)",
            InterfaceLanguage::English => "Attendee email (optional)",
        }
    }

    pub fn call_strip_collapse_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Teilnehmerleiste einklappen",
            InterfaceLanguage::English => "Collapse participant strip",
        }
    }

    pub fn call_strip_expand_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Teilnehmerleiste ausklappen",
            InterfaceLanguage::English => "Expand participant strip",
        }
    }

    pub fn call_strip_participants_label(&self, count: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Teilnehmer ({count})"),
            InterfaceLanguage::English => format!("Participants ({count})"),
        }
    }

    pub fn send_call_chat_text(&mut self, text: &str) -> Result<(), ProviderError> {
        let conversation_id = self
            .call
            .active_call_conversation_id
            .clone()
            .ok_or_else(|| ProviderError::new(self.settings_conversation_missing()))?;
        let account_id = self
            .call_chat_account(&conversation_id)
            .ok_or_else(|| ProviderError::new(self.settings_conversation_missing()))?;
        self.send_text_on_account(&account_id, &conversation_id, text)
    }

    pub fn active_call_participants(&self) -> Vec<Participant> {
        if self.active_call_account().is_none() {
            return Vec::new();
        }
        let conv_participants = self
            .call
            .active_call_conversation_id
            .as_deref()
            .and_then(|id| self.conversation_participants.get(id));

        if let Some(surface) = self.call_media_surface()
            && !surface.tiles.is_empty()
        {
            let mut out: Vec<Participant> = Vec::new();
            for tile in surface.tiles {
                let mut participant = tile.participant;
                if participant.email.is_none()
                    && let Some(list) = conv_participants
                    && let Some(known) = list.iter().find(|p| p.id == participant.id)
                {
                    participant.email = known.email.clone();
                }
                if !out.iter().any(|existing| existing.id == participant.id) {
                    out.push(participant);
                }
            }
            return out;
        }

        if let Some(list) = conv_participants
            && !list.is_empty()
        {
            return list.clone();
        }

        if let Some(conv_id) = self.call.active_call_conversation_id.as_deref()
            && let Some(conv) = self.cached_conversations.iter().find(|c| c.id == conv_id)
        {
            return vec![Participant {
                id: conv.id.clone(),
                display_name: conv.title.clone(),
                email: None,
            }];
        }

        Vec::new()
    }

    pub fn active_cockpit_participant(&self) -> Option<Participant> {
        let participants = self.active_call_participants();
        if let Some(selected_id) = self.call.cockpit_selected_participant_id.as_deref()
            && let Some(found) = participants.iter().find(|p| p.id == selected_id)
        {
            return Some(found.clone());
        }
        participants.into_iter().next()
    }

    pub fn select_cockpit_participant(&mut self, participant_id: &str) -> bool {
        let exists = self
            .active_call_participants()
            .into_iter()
            .any(|p| p.id == participant_id);
        if exists {
            self.call.cockpit_selected_participant_id = Some(participant_id.to_string());
            self.call.cockpit_opened_mail_id = None;
            true
        } else {
            false
        }
    }

    pub fn call_cockpit_mails(&self, now_epoch_secs: i64) -> CockpitMailsViewModel {
        let active_participant = self.active_cockpit_participant();
        let participant_chips = self.cockpit_participant_chips(active_participant.as_ref());
        let email = active_participant
            .as_ref()
            .and_then(|p| p.email.as_deref())
            .map(normalize_email)
            .filter(|e| !e.is_empty());

        let Some(email) = email else {
            return CockpitMailsViewModel {
                participant_chips,
                active_participant,
                person_id: None,
                email: None,
                missing_identity_notice: Some(self.person_missing_mail_identity().to_string()),
                empty_notice: None,
                items: Vec::new(),
            };
        };

        let person = self.person_mail_index.resolve_by_email(&email);
        let person_id = person.map(|p| p.id.clone());
        let messages = person_id
            .as_ref()
            .map(|id| {
                self.person_mail_index
                    .history_for(id, self.context_filter, now_epoch_secs)
            })
            .unwrap_or_default();

        let items: Vec<CockpitMailItem> = messages
            .into_iter()
            .map(|message| {
                let expanded =
                    self.call.cockpit_opened_mail_id.as_deref() == Some(message.id.as_str());
                let display_subject = if message.subject.is_empty() {
                    self.person_missing_subject().to_string()
                } else {
                    message.subject.clone()
                };
                let body = if expanded { message.body.clone() } else { None };
                let attachments = if expanded {
                    message.attachments.clone()
                } else {
                    Vec::new()
                };
                CockpitMailItem {
                    message,
                    display_subject,
                    expanded,
                    body,
                    attachments,
                }
            })
            .collect();

        let empty_notice = items
            .is_empty()
            .then(|| self.call_cockpit_no_mails_label().to_string());

        CockpitMailsViewModel {
            participant_chips,
            active_participant,
            person_id,
            email: Some(email),
            missing_identity_notice: None,
            empty_notice,
            items,
        }
    }

    pub fn toggle_cockpit_mail_open(&mut self, message_id: &str) -> bool {
        if self.call.cockpit_opened_mail_id.as_deref() == Some(message_id) {
            self.call.cockpit_opened_mail_id = None;
            false
        } else {
            self.call.cockpit_opened_mail_id = Some(message_id.to_string());
            true
        }
    }

    pub fn call_cockpit_kalender(&self, now: DateTime<Local>) -> CockpitKalenderViewModel {
        let active_participant = self.active_cockpit_participant();
        let participant_chips = self.cockpit_participant_chips(active_participant.as_ref());
        let visible = self.visible_events();
        let mut shared_events: Vec<UnifiedEvent> = active_participant
            .as_ref()
            .map(|participant| {
                visible
                    .iter()
                    .copied()
                    .filter(|ev| event_matches_participant(ev, participant))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        shared_events.sort_by_key(|ev| ev.start_epoch_secs);

        let free_slots = self.upcoming_free_slots(now, &visible, 4);

        CockpitKalenderViewModel {
            participant_chips,
            active_participant,
            shared_events,
            free_slots,
        }
    }

    pub fn schedule_event_with_cockpit_participant(
        &mut self,
        slot: Option<CockpitFreeSlot>,
        now: DateTime<Local>,
    ) -> Result<EventEditorPrefill, ProviderError> {
        let participant = self.active_cockpit_participant().ok_or_else(|| {
            ProviderError::new(match self.interface_language {
                InterfaceLanguage::German => "Kein aktiver Call-Participant gefunden",
                InterfaceLanguage::English => "No active Call Participant found",
            })
        })?;
        let chosen_slot = match slot {
            Some(s) => s,
            None => {
                let visible = self.visible_events();
                self.upcoming_free_slots(now, &visible, 1)
                    .into_iter()
                    .next()
                    .unwrap_or_else(|| {
                        let start = now.timestamp() + 1800;
                        CockpitFreeSlot {
                            start_epoch_secs: start,
                            end_epoch_secs: start + 1800,
                            label: String::new(),
                        }
                    })
            }
        };
        let attendee_email = participant
            .email
            .as_deref()
            .map(normalize_email)
            .filter(|e| !e.is_empty());
        let prefill = EventEditorPrefill {
            event_id: None,
            title: format!("Follow-up · {}", participant.display_name),
            start_epoch_secs: chosen_slot.start_epoch_secs,
            end_epoch_secs: chosen_slot.end_epoch_secs,
            description: attendee_email
                .as_deref()
                .map(|email| format!("Teilnehmer: {email}")),
            location: None,
            attendee_email,
        };
        self.event_editor_prefill = Some(prefill.clone());
        self.composer_prefill = None;
        self.set_section(HubSection::Calendar);
        Ok(prefill)
    }

    fn upcoming_free_slots(
        &self,
        now: DateTime<Local>,
        visible: &[&UnifiedEvent],
        max_slots: usize,
    ) -> Vec<CockpitFreeSlot> {
        let today = now.date_naive();
        let now_ts = now.timestamp();
        let mut slots = Vec::new();

        for day_offset in 0..7_i64 {
            let date = today + Duration::days(day_offset);
            for minutes in (8 * 60..18 * 60).step_by(30) {
                let Some(start_t) = NaiveTime::from_hms_opt(minutes / 60, minutes % 60, 0) else {
                    continue;
                };
                let end_minutes = minutes + 30;
                let Some(end_t) = NaiveTime::from_hms_opt(end_minutes / 60, end_minutes % 60, 0)
                else {
                    continue;
                };
                let Some(local_start) = Local
                    .from_local_datetime(&NaiveDateTime::new(date, start_t))
                    .earliest()
                else {
                    continue;
                };
                let Some(local_end) = Local
                    .from_local_datetime(&NaiveDateTime::new(date, end_t))
                    .earliest()
                else {
                    continue;
                };
                let start_ts = local_start.timestamp();
                let end_ts = local_end.timestamp();
                if start_ts < now_ts {
                    continue;
                }
                let busy = visible.iter().any(|ev| {
                    ev.all_day_date.is_none()
                        && ev.start_epoch_secs < end_ts
                        && ev.end_epoch_secs > start_ts
                });
                if busy {
                    continue;
                }
                let day_prefix = match (self.interface_language, day_offset) {
                    (InterfaceLanguage::German, 0) => "Heute".to_string(),
                    (InterfaceLanguage::German, 1) => "Morgen".to_string(),
                    (InterfaceLanguage::English, 0) => "Today".to_string(),
                    (InterfaceLanguage::English, 1) => "Tomorrow".to_string(),
                    _ => date.format("%Y-%m-%d").to_string(),
                };
                let label = format!(
                    "{day_prefix} · {}–{}",
                    start_t.format("%H:%M"),
                    end_t.format("%H:%M")
                );
                slots.push(CockpitFreeSlot {
                    start_epoch_secs: start_ts,
                    end_epoch_secs: end_ts,
                    label,
                });
                if slots.len() >= max_slots {
                    return slots;
                }
            }
        }
        slots
    }

    fn cockpit_widget_title(&self, widget: CompanionWidget) -> String {
        let single_peer = {
            let participants = self.active_call_participants();
            (participants.len() == 1)
                .then(|| participants.into_iter().next())
                .flatten()
                .map(|p| p.display_name.trim().to_string())
                .filter(|name| !name.is_empty())
        };
        match widget {
            CompanionWidget::Chat => match self
                .call
                .active_call_conversation_id
                .as_deref()
                .and_then(|id| self.cached_conversations.iter().find(|c| c.id == id))
                .map(|c| c.title.as_str())
            {
                Some(peer) => format!("In-Call-Chat · {peer}"),
                None => "In-Call-Chat".to_string(),
            },
            CompanionWidget::Mails => match single_peer {
                Some(peer) => format!("Mails · {peer}"),
                None => "Mails".to_string(),
            },
            CompanionWidget::Kalender => {
                let calendar = self.call_cockpit_calendar_label();
                match single_peer {
                    Some(peer) => format!("{calendar} · {peer}"),
                    None => calendar.to_string(),
                }
            }
        }
    }
}

fn event_matches_participant(ev: &UnifiedEvent, participant: &Participant) -> bool {
    let email = participant
        .email
        .as_deref()
        .map(normalize_email)
        .filter(|e| !e.is_empty());
    let name = participant.display_name.trim().to_ascii_lowercase();

    let mut haystacks = vec![ev.title.as_str()];
    if let Some(desc) = ev.description.as_deref() {
        haystacks.push(desc);
    }
    if let Some(loc) = ev.location.as_deref() {
        haystacks.push(loc);
    }

    haystacks.into_iter().any(|raw| {
        let lower = raw.to_ascii_lowercase();
        if let Some(ref email) = email
            && lower.contains(email)
        {
            return true;
        }
        if name.is_empty() {
            return false;
        }
        if name.len() >= 3 {
            lower.contains(&name)
        } else {
            lower
                .split(|c: char| !c.is_alphanumeric())
                .any(|token| token == name)
        }
    })
}

#[cfg(test)]
pub(super) mod tests;
