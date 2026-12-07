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
    pub email: Option<String>,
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
        let layout = &self.config.call_cockpit;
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
                make_pill(CompanionWidget::Kalender, "Kalender"),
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
        self.config.call_cockpit.placement_mut(widget).open = open;
        if widget == CompanionWidget::Chat && open {
            self.clear_active_call_chat_unread();
        }
        self.persist_config()
    }

    pub fn toggle_cockpit_widget(&mut self, widget: CompanionWidget) -> Result<bool, StoreError> {
        let next = !self.config.call_cockpit.placement(widget).open;
        self.set_cockpit_widget_open(widget, next)?;
        Ok(next)
    }

    pub fn move_cockpit_widget(
        &mut self,
        widget: CompanionWidget,
        target_slot: CockpitSlot,
    ) -> Result<(), StoreError> {
        self.config.call_cockpit.move_widget(widget, target_slot);
        if widget == CompanionWidget::Chat {
            self.clear_active_call_chat_unread();
        }
        self.persist_config()
    }

    pub fn reset_cockpit_layout(&mut self) -> Result<(), StoreError> {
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
        self.send_conversation_text(&conversation_id, text)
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

    fn cockpit_participant_chips(
        &self,
        active: Option<&Participant>,
    ) -> Vec<CockpitParticipantChip> {
        let participants = self.active_call_participants();
        if participants.len() <= 1 {
            return Vec::new();
        }
        let active_id = active.map(|p| p.id.as_str());
        participants
            .into_iter()
            .map(|p| {
                let selected = Some(p.id.as_str()) == active_id;
                CockpitParticipantChip {
                    id: p.id,
                    display_name: p.display_name,
                    email: p.email,
                    selected,
                }
            })
            .collect()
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
            CompanionWidget::Kalender => match single_peer {
                Some(peer) => format!("Kalender · {peer}"),
                None => "Kalender".to_string(),
            },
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
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;
    use xbabel_core::{
        AccountId, ChatLine, ContextKind, ConversationKind, ConversationSummary, ProviderKind,
    };
    use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    fn hub_with_active_org_call() -> (HubController, AccountId) {
        let org = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                org.clone(),
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: org.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_conversation_messages(
                "19:ada_me@unq.gbl.spaces",
                vec![ChatLine::plain("1000", "hi")],
                1000,
            ),
        );
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub.refresh_live_inbox();
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
        (hub, org)
    }

    #[test]
    fn default_call_cockpit_mounts_chat_bottom_mails_right_top_kalender_right_bottom_with_live_in_call_chat()
     {
        let (mut hub, _org) = hub_with_active_org_call();
        let view = hub.call_cockpit_view();

        assert_eq!(
            view.bottom.as_ref().map(|panel| (panel.widget, panel.slot)),
            Some((CompanionWidget::Chat, CockpitSlot::Bottom))
        );
        assert_eq!(
            view.right_top
                .as_ref()
                .map(|panel| (panel.widget, panel.slot)),
            Some((CompanionWidget::Mails, CockpitSlot::RightTop))
        );
        assert_eq!(
            view.right_bottom
                .as_ref()
                .map(|panel| (panel.widget, panel.slot)),
            Some((CompanionWidget::Kalender, CockpitSlot::RightBottom))
        );
        assert_eq!(
            view.chat_conversation_id.as_deref(),
            Some("19:ada_me@unq.gbl.spaces")
        );

        hub.send_call_chat_text("hello in call")
            .expect("send in-call chat immediately");
        assert_eq!(
            hub.call_chat_lines().last().map(|line| line.body.as_str()),
            Some("hello in call")
        );
    }

    #[test]
    fn cockpit_collapse_bottom_reclaims_height_and_shows_chat_unread_badge() {
        use chrono::Utc;
        use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};

        let (mut hub, org) = hub_with_active_org_call();
        let initial = hub.call_cockpit_view();
        assert!(!initial.geometry.media_full_height);
        assert_eq!(initial.reset_label, "Reset");
        assert_eq!(initial.pills[0].label, "Chat");
        assert!(initial.pills[0].open);

        let open_after_collapse = hub
            .toggle_cockpit_widget(CompanionWidget::Chat)
            .expect("collapse chat");
        assert!(!open_after_collapse);

        let collapsed = hub.call_cockpit_view();
        assert!(collapsed.bottom.is_none());
        assert!(collapsed.geometry.media_full_height);
        assert!(!collapsed.geometry.media_full_width);
        assert!(!collapsed.geometry.media_full_stage);
        assert!(!collapsed.pills[0].open);

        hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
            account_id: org,
            event: MessageEvent {
                resource_type: "NewMessage".into(),
                kind: EventKind::NewMessage,
                conversation_id: Some("19:ada_me@unq.gbl.spaces".into()),
                message_id: Some("m-unread-1".into()),
                received_at: Utc::now(),
            },
            line: Some(ChatLine::plain("m-unread-1", "ping while collapsed")),
        });

        let with_unread = hub.call_cockpit_view();
        assert_eq!(with_unread.pills[0].unread_count, 1);
        assert_eq!(with_unread.pills[0].label, "Chat (1)");

        let open_after_expand = hub
            .toggle_cockpit_widget(CompanionWidget::Chat)
            .expect("expand chat");
        assert!(open_after_expand);

        let expanded = hub.call_cockpit_view();
        assert!(expanded.bottom.is_some());
        assert!(!expanded.geometry.media_full_height);
        assert_eq!(expanded.pills[0].unread_count, 0);
        assert_eq!(expanded.pills[0].label, "Chat");
        assert!(expanded.pills[0].open);
    }

    #[test]
    fn cockpit_collapse_right_reclaims_width_and_all_reclaims_full_stage() {
        let (mut hub, _org) = hub_with_active_org_call();

        hub.set_cockpit_widget_open(CompanionWidget::Mails, false)
            .expect("collapse mails");
        let one_right = hub.call_cockpit_view();
        assert!(one_right.geometry.has_right_column);
        assert!(!one_right.geometry.media_full_width);
        assert!(one_right.right_top.is_none());
        assert!(one_right.right_bottom.is_some());
        assert!(
            one_right.geometry.right_widget_fills,
            "remaining right widget must fill freed height"
        );

        hub.set_cockpit_widget_open(CompanionWidget::Kalender, false)
            .expect("collapse kalender");
        let no_right = hub.call_cockpit_view();
        assert!(!no_right.geometry.has_right_column);
        assert!(!no_right.geometry.right_widget_fills);
        assert!(no_right.geometry.media_full_width);
        assert!(!no_right.geometry.media_full_height);
        assert!(!no_right.geometry.media_full_stage);

        hub.set_cockpit_widget_open(CompanionWidget::Chat, false)
            .expect("collapse chat");
        let all_collapsed = hub.call_cockpit_view();
        assert!(all_collapsed.geometry.media_full_height);
        assert!(all_collapsed.geometry.media_full_width);
        assert!(all_collapsed.geometry.media_full_stage);
    }

    #[test]
    fn cockpit_move_widget_swaps_with_occupant_and_reset_restores_defaults() {
        let (mut hub, _org) = hub_with_active_org_call();
        let initial = hub.call_cockpit_view();
        let bottom = initial.bottom.as_ref().expect("bottom chat");
        assert_eq!(
            bottom
                .slot_buttons
                .iter()
                .map(|b| (b.slot, b.label, b.active))
                .collect::<Vec<_>>(),
            vec![
                (CockpitSlot::Bottom, "Unten", true),
                (CockpitSlot::RightTop, "Rechts ↑", false),
                (CockpitSlot::RightBottom, "Rechts ↓", false),
            ]
        );

        hub.move_cockpit_widget(CompanionWidget::Chat, CockpitSlot::RightTop)
            .expect("move chat to right-top");
        let swapped = hub.call_cockpit_view();
        assert_eq!(
            swapped.right_top.as_ref().map(|p| p.widget),
            Some(CompanionWidget::Chat)
        );
        assert_eq!(
            swapped.bottom.as_ref().map(|p| p.widget),
            Some(CompanionWidget::Mails)
        );
        assert_eq!(
            swapped.right_bottom.as_ref().map(|p| p.widget),
            Some(CompanionWidget::Kalender)
        );
        assert!(swapped.right_top.as_ref().expect("right-top").slot_buttons[1].active);

        hub.set_cockpit_widget_open(CompanionWidget::Kalender, false)
            .expect("collapse kalender");
        hub.reset_cockpit_layout().expect("reset layout");
        let reset = hub.call_cockpit_view();
        assert_eq!(
            reset.bottom.as_ref().map(|p| p.widget),
            Some(CompanionWidget::Chat)
        );
        assert_eq!(
            reset.right_top.as_ref().map(|p| p.widget),
            Some(CompanionWidget::Mails)
        );
        assert_eq!(
            reset.right_bottom.as_ref().map(|p| p.widget),
            Some(CompanionWidget::Kalender)
        );
    }

    #[test]
    fn cockpit_layout_persists_across_hub_restart() {
        let dir = tempfile::tempdir().expect("tempdir");
        let config_path = dir.path().join("config.toml");
        {
            let store = SqliteHubStore::open_in_memory().expect("store");
            let mut hub = HubController::boot_with_secrets(
                HubConfig::default(),
                Some(config_path.clone()),
                Box::new(store),
                Box::new(InMemorySecretStore::default()),
            )
            .expect("boot");

            hub.move_cockpit_widget(CompanionWidget::Kalender, CockpitSlot::Bottom)
                .expect("move kalender to bottom");
            hub.set_cockpit_widget_open(CompanionWidget::Mails, false)
                .expect("collapse mails");
        }

        let reloaded_cfg = xbabel_store::load_config(&config_path).expect("reload config");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot_with_secrets(
            reloaded_cfg,
            Some(config_path),
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("re-boot");

        let view = hub.call_cockpit_view();
        assert_eq!(
            view.bottom.as_ref().map(|p| p.widget),
            Some(CompanionWidget::Kalender)
        );
        assert_eq!(
            view.right_bottom.as_ref().map(|p| p.widget),
            Some(CompanionWidget::Chat)
        );
        assert!(view.right_top.is_none());
        assert!(!view.pills[1].open);
        assert!(view.pills[0].open);
        assert!(view.pills[2].open);
    }

    #[test]
    fn duplicate_cockpit_slots_normalize_on_hub_boot() {
        let mut config = HubConfig::default();
        config.call_cockpit.mails.slot = CockpitSlot::Bottom;
        config.call_cockpit.kalender.slot = CockpitSlot::Bottom;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        let view = hub.call_cockpit_view();

        let mounted: Vec<CompanionWidget> = [
            view.bottom.as_ref().map(|p| p.widget),
            view.right_top.as_ref().map(|p| p.widget),
            view.right_bottom.as_ref().map(|p| p.widget),
        ]
        .into_iter()
        .flatten()
        .collect();
        assert_eq!(mounted.len(), 3);
        assert!(mounted.contains(&CompanionWidget::Chat));
        assert!(mounted.contains(&CompanionWidget::Mails));
        assert!(mounted.contains(&CompanionWidget::Kalender));
    }

    #[test]
    fn active_call_account_covers_dialing_and_connected_calls_and_clears_on_hangup() {
        let (mut hub, org) = hub_with_active_org_call();
        assert_eq!(hub.active_call_account(), Some(&org));

        hub.hangup_call(&org).expect("hangup");
        assert_eq!(hub.active_call_account(), None);

        hub.apply_call_event(
            org.clone(),
            xbabel_core::CallEvent::State(xbabel_core::CallState::Dialing),
        );
        assert_eq!(hub.active_call_account(), Some(&org));
    }

    #[test]
    fn call_cockpit_mails_resolves_active_participant_and_expands_body_and_attachments() {
        use xbabel_core::{
            AddressBookEntry, CallEvent, CallMediaSurface, CallTile, MailAttachmentMeta,
            MailMessage, Participant,
        };

        let (mut hub, org) = hub_with_active_org_call();
        let ada = Participant {
            id: "ada".into(),
            display_name: "Ada Lovelace".into(),
            email: Some("ada@example.com".into()),
        };
        hub.apply_call_event(
            org,
            CallEvent::Media(CallMediaSurface {
                tiles: vec![CallTile { participant: ada }],
                shared_screen: None,
            }),
        );
        hub.person_mail_index_mut()
            .ingest_address_book(vec![AddressBookEntry {
                source_id: "ab-work".into(),
                display_name: "Ada Lovelace".into(),
                emails: vec!["ada@example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            }]);
        hub.person_mail_index_mut().ingest_mail(vec![
            MailMessage {
                id: "m-work".into(),
                source_id: "mail-work".into(),
                context: ContextKind::Work,
                subject: "Messwerte Q4".into(),
                snippet: "Siehe Anhang".into(),
                sent_at_epoch_secs: 1_700_000_200,
                from: vec!["ada@example.com".into()],
                to: Vec::new(),
                cc: Vec::new(),
                bcc: Vec::new(),
                body: Some("Hallo, hier sind die Messwerte für Q4.".into()),
                attachments: vec![MailAttachmentMeta {
                    name: "messwerte-q4.pdf".into(),
                    size_bytes: 2048,
                    content_type: "application/pdf".into(),
                }],
            },
            MailMessage {
                id: "m-personal".into(),
                source_id: "mail-personal".into(),
                context: ContextKind::Personal,
                subject: "Wochenende".into(),
                snippet: "Bergtour".into(),
                sent_at_epoch_secs: 1_700_000_100,
                from: vec!["ada@example.com".into()],
                to: Vec::new(),
                cc: Vec::new(),
                bcc: Vec::new(),
                body: Some("Samstag 08:00?".into()),
                attachments: Vec::new(),
            },
        ]);

        hub.set_context_filter(ContextFilter::Work);
        let view = hub.call_cockpit_mails(1_700_000_300);
        assert_eq!(
            view.active_participant
                .as_ref()
                .map(|p| p.display_name.as_str()),
            Some("Ada Lovelace")
        );
        assert!(view.person_id.is_some());
        assert_eq!(view.email.as_deref(), Some("ada@example.com"));
        assert!(view.missing_identity_notice.is_none());
        assert_eq!(view.items.len(), 1);
        assert_eq!(view.items[0].message.id, "m-work");
        assert!(!view.items[0].expanded);
        assert!(view.items[0].body.is_none());
        assert!(view.items[0].attachments.is_empty());

        assert!(hub.toggle_cockpit_mail_open("m-work"));
        let expanded = hub.call_cockpit_mails(1_700_000_300);
        assert!(expanded.items[0].expanded);
        assert_eq!(
            expanded.items[0].body.as_deref(),
            Some("Hallo, hier sind die Messwerte für Q4.")
        );
        assert_eq!(expanded.items[0].attachments.len(), 1);
        assert_eq!(expanded.items[0].attachments[0].name, "messwerte-q4.pdf");
        assert_eq!(expanded.items[0].attachments[0].size_bytes, 2048);

        assert!(!hub.toggle_cockpit_mail_open("m-work"));
        let collapsed = hub.call_cockpit_mails(1_700_000_300);
        assert!(!collapsed.items[0].expanded);
    }

    #[test]
    fn call_cockpit_mails_shows_missing_identity_notice_when_participant_has_no_email() {
        let (mut hub, _org) = hub_with_active_org_call();

        let de_view = hub.call_cockpit_mails(1_700_000_300);
        assert_eq!(
            de_view
                .active_participant
                .as_ref()
                .map(|p| p.display_name.as_str()),
            Some("Ada")
        );
        assert!(de_view.person_id.is_none());
        assert!(de_view.email.is_none());
        assert!(de_view.items.is_empty());
        assert_eq!(
            de_view.missing_identity_notice.as_deref(),
            Some("keine Mail-Identität")
        );

        hub.resolve_interface_language("en");
        let en_view = hub.call_cockpit_mails(1_700_000_300);
        assert_eq!(
            en_view.missing_identity_notice.as_deref(),
            Some("No mail identity")
        );
    }

    #[test]
    fn call_cockpit_kalender_lists_matching_events_and_upcoming_free_slots() {
        use chrono::{Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
        use xbabel_core::{CallEvent, CallMediaSurface, CallTile, Participant, UnifiedEvent};

        let (mut hub, org) = hub_with_active_org_call();
        let ada = Participant {
            id: "ada".into(),
            display_name: "Ada Lovelace".into(),
            email: Some("ada@example.com".into()),
        };
        hub.apply_call_event(
            org,
            CallEvent::Media(CallMediaSurface {
                tiles: vec![CallTile { participant: ada }],
                shared_screen: None,
            }),
        );

        let day = NaiveDate::from_ymd_opt(2026, 12, 3).expect("date");
        let local_ts = |h: u32, m: u32| -> i64 {
            let ndt = NaiveDateTime::new(day, NaiveTime::from_hms_opt(h, m, 0).expect("time"));
            Local
                .from_local_datetime(&ndt)
                .single()
                .expect("local")
                .timestamp()
        };
        let now = Local
            .from_local_datetime(&NaiveDateTime::new(
                day,
                NaiveTime::from_hms_opt(9, 45, 0).expect("time"),
            ))
            .single()
            .expect("now");

        // Store 3 events: one matching by email in description, one by name in title, one unrelated busy block 10:00-11:00.
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-email".into(),
                title: "Architektur-Review".into(),
                start_epoch_secs: local_ts(14, 0),
                end_epoch_secs: local_ts(15, 0),
                description: Some("Teilnehmer: ada@example.com".into()),
                ..UnifiedEvent::default()
            })
            .expect("upsert");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-name".into(),
                title: "1:1 Ada Lovelace".into(),
                start_epoch_secs: local_ts(11, 30),
                end_epoch_secs: local_ts(12, 0),
                ..UnifiedEvent::default()
            })
            .expect("upsert");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-busy".into(),
                title: "Zahnarzt".into(),
                start_epoch_secs: local_ts(10, 0),
                end_epoch_secs: local_ts(11, 0),
                ..UnifiedEvent::default()
            })
            .expect("upsert");

        let mut hub_with_events =
            HubController::boot(hub.config().clone(), Box::new(store)).expect("boot");
        hub_with_events.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub_with_events.attach_org_library_call(TeamsOrgLibraryCall::connected(
            AccountId("teams-org".into()),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub_with_events.refresh_live_inbox();
        hub_with_events
            .place_call("19:ada_me@unq.gbl.spaces")
            .expect("call");
        hub_with_events.apply_call_event(
            AccountId("teams-org".into()),
            CallEvent::Media(CallMediaSurface {
                tiles: vec![CallTile {
                    participant: Participant {
                        id: "ada".into(),
                        display_name: "Ada Lovelace".into(),
                        email: Some("ada@example.com".into()),
                    },
                }],
                shared_screen: None,
            }),
        );

        let kalender = hub_with_events.call_cockpit_kalender(now);
        assert_eq!(
            kalender
                .shared_events
                .iter()
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>(),
            vec!["ev-name", "ev-email"]
        );
        // 10:00-11:00 is blocked by Zahnarzt and 11:30-12:00 is blocked by ev-name,
        // so the first two free slots are 11:00-11:30 and 12:00-12:30.
        assert!(!kalender.free_slots.is_empty());
        assert_eq!(kalender.free_slots[0].start_epoch_secs, local_ts(11, 0));
        assert_eq!(kalender.free_slots[0].end_epoch_secs, local_ts(11, 30));
        assert_eq!(kalender.free_slots[1].start_epoch_secs, local_ts(12, 0));
        assert_eq!(kalender.free_slots[1].end_epoch_secs, local_ts(12, 30));
    }

    #[test]
    fn call_cockpit_kalender_schedule_action_and_slot_pick_prefill_event_editor_with_participant_email()
     {
        use chrono::{Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
        use xbabel_core::{CallEvent, CallMediaSurface, CallTile, Participant};

        let (mut hub, org) = hub_with_active_org_call();
        hub.apply_call_event(
            org,
            CallEvent::Media(CallMediaSurface {
                tiles: vec![CallTile {
                    participant: Participant {
                        id: "ada".into(),
                        display_name: "Ada Lovelace".into(),
                        email: Some("Ada@Example.com".into()),
                    },
                }],
                shared_screen: None,
            }),
        );
        let day = NaiveDate::from_ymd_opt(2026, 12, 3).expect("date");
        let now = Local
            .from_local_datetime(&NaiveDateTime::new(
                day,
                NaiveTime::from_hms_opt(9, 45, 0).expect("time"),
            ))
            .single()
            .expect("now");

        let kalender = hub.call_cockpit_kalender(now);
        assert!(kalender.free_slots.len() >= 2);
        let picked_slot = kalender.free_slots[1].clone();

        hub.schedule_event_with_cockpit_participant(Some(picked_slot.clone()), now)
            .expect("schedule with picked slot");
        assert_eq!(hub.section(), HubSection::Calendar);
        let prefill = hub.take_event_editor_prefill().expect("prefill");
        assert_eq!(prefill.event_id, None);
        assert_eq!(prefill.attendee_email.as_deref(), Some("ada@example.com"));
        assert_eq!(prefill.start_epoch_secs, picked_slot.start_epoch_secs);
        assert_eq!(prefill.end_epoch_secs, picked_slot.end_epoch_secs);
        assert!(prefill.title.contains("Ada Lovelace"));

        // Returning to Calls and clicking "Termin mit Person erstellen" (no explicit slot)
        // prefills the participant's email and defaults to the first upcoming free slot.
        hub.return_to_active_call();
        hub.schedule_event_with_cockpit_participant(None, now)
            .expect("schedule without explicit slot");
        assert_eq!(hub.section(), HubSection::Calendar);
        let default_prefill = hub.take_event_editor_prefill().expect("default prefill");
        assert_eq!(
            default_prefill.attendee_email.as_deref(),
            Some("ada@example.com")
        );
        assert_eq!(
            default_prefill.start_epoch_secs,
            kalender.free_slots[0].start_epoch_secs
        );
        assert_eq!(
            default_prefill.end_epoch_secs,
            kalender.free_slots[0].end_epoch_secs
        );
    }

    #[test]
    fn call_cockpit_group_call_participant_chips_switch_mails_and_kalender() {
        use chrono::{Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
        use xbabel_core::{
            AddressBookEntry, CallEvent, CallMediaSurface, CallTile, MailMessage, Participant,
            UnifiedEvent,
        };

        let day = NaiveDate::from_ymd_opt(2026, 12, 3).expect("date");
        let ts = |h: u32, m: u32| -> i64 {
            Local
                .from_local_datetime(&NaiveDateTime::new(
                    day,
                    NaiveTime::from_hms_opt(h, m, 0).expect("time"),
                ))
                .single()
                .expect("ts")
                .timestamp()
        };
        let now = Local
            .from_local_datetime(&NaiveDateTime::new(
                day,
                NaiveTime::from_hms_opt(9, 0, 0).expect("time"),
            ))
            .single()
            .expect("now");

        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-ada".into(),
                title: "Ada Design".into(),
                start_epoch_secs: ts(10, 0),
                end_epoch_secs: ts(10, 30),
                ..UnifiedEvent::default()
            })
            .expect("upsert");
        store
            .upsert_unified_event(&UnifiedEvent {
                id: "ev-linus".into(),
                title: "Kernel Sync".into(),
                start_epoch_secs: ts(11, 0),
                end_epoch_secs: ts(11, 30),
                description: Some("mit linus@example.com".into()),
                ..UnifiedEvent::default()
            })
            .expect("upsert");

        let org = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "19:group@thread.v2".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Group,
                title: "Architektur".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub.refresh_live_inbox();
        hub.place_call("19:group@thread.v2").expect("group call");
        hub.apply_call_event(
            org,
            CallEvent::Media(CallMediaSurface {
                tiles: vec![
                    CallTile {
                        participant: Participant {
                            id: "ada".into(),
                            display_name: "Ada".into(),
                            email: Some("ada@example.com".into()),
                        },
                    },
                    CallTile {
                        participant: Participant {
                            id: "linus".into(),
                            display_name: "Linus".into(),
                            email: Some("linus@example.com".into()),
                        },
                    },
                ],
                shared_screen: None,
            }),
        );
        hub.person_mail_index_mut().ingest_address_book(vec![
            AddressBookEntry {
                source_id: "ab".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "ab".into(),
                display_name: "Linus".into(),
                emails: vec!["linus@example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
        ]);
        hub.person_mail_index_mut().ingest_mail(vec![
            MailMessage {
                id: "m-ada".into(),
                source_id: "m".into(),
                context: ContextKind::Work,
                subject: "Ada Mail".into(),
                snippet: "s".into(),
                sent_at_epoch_secs: ts(8, 0),
                from: vec!["ada@example.com".into()],
                to: Vec::new(),
                cc: Vec::new(),
                bcc: Vec::new(),
                body: Some("Ada Body".into()),
                attachments: Vec::new(),
            },
            MailMessage {
                id: "m-linus".into(),
                source_id: "m".into(),
                context: ContextKind::Work,
                subject: "Linus Mail".into(),
                snippet: "s".into(),
                sent_at_epoch_secs: ts(8, 30),
                from: vec!["linus@example.com".into()],
                to: Vec::new(),
                cc: Vec::new(),
                bcc: Vec::new(),
                body: Some("Linus Body".into()),
                attachments: Vec::new(),
            },
        ]);

        let mails_before = hub.call_cockpit_mails(ts(9, 0));
        let kal_before = hub.call_cockpit_kalender(now);
        assert_eq!(mails_before.participant_chips.len(), 2);
        assert!(mails_before.participant_chips[0].selected);
        assert!(!mails_before.participant_chips[1].selected);
        assert_eq!(kal_before.participant_chips, mails_before.participant_chips);
        assert_eq!(mails_before.items[0].message.id, "m-ada");
        assert_eq!(kal_before.shared_events[0].id, "ev-ada");

        assert!(hub.select_cockpit_participant("linus"));
        let mails_after = hub.call_cockpit_mails(ts(9, 0));
        let kal_after = hub.call_cockpit_kalender(now);
        assert!(!mails_after.participant_chips[0].selected);
        assert!(mails_after.participant_chips[1].selected);
        assert_eq!(kal_after.participant_chips, mails_after.participant_chips);
        assert_eq!(mails_after.items[0].message.id, "m-linus");
        assert_eq!(kal_after.shared_events[0].id, "ev-linus");

        hub.schedule_event_with_cockpit_participant(None, now)
            .expect("schedule");
        let prefill = hub.take_event_editor_prefill().expect("prefill");
        assert_eq!(prefill.attendee_email.as_deref(), Some("linus@example.com"));
    }

    #[test]
    fn call_cockpit_companion_labels_respect_interface_language() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        hub.resolve_interface_language("de");
        assert_eq!(
            hub.call_cockpit_create_event_with_person_label(),
            "Termin mit Person erstellen"
        );
        assert_eq!(hub.call_cockpit_pick_slot_label(), "Wählen");

        hub.resolve_interface_language("en");
        assert_eq!(
            hub.call_cockpit_create_event_with_person_label(),
            "Create event with person"
        );
        assert_eq!(hub.call_cockpit_pick_slot_label(), "Pick");
    }

    #[test]
    fn call_directory_person_resolves_mails_and_kalender_before_media_tiles_arrive() {
        use chrono::Local;
        use xbabel_core::{AddressBookEntry, DirectoryPerson, MailMessage};

        let org = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(org.clone(), Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub.note_live_session(org.clone(), 9222);
        hub.person_mail_index_mut()
            .ingest_address_book(vec![AddressBookEntry {
                source_id: "ab".into(),
                display_name: "Ada Lovelace".into(),
                emails: vec!["ada@example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            }]);
        hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
            id: "m1".into(),
            source_id: "mail".into(),
            context: ContextKind::Work,
            subject: "Agenda".into(),
            snippet: "Details".into(),
            sent_at_epoch_secs: 1_700_000_000,
            from: vec!["ada@example.com".into()],
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            body: Some("Full agenda".into()),
            attachments: Vec::new(),
        }]);

        let dir_person = DirectoryPerson {
            id: "8:orgid:ada".into(),
            account_id: org,
            display_name: "Ada Lovelace".into(),
            email: Some("ada@example.com".into()),
        };
        hub.call_directory_person(&dir_person, xbabel_core::CallStartMedia::Audio)
            .expect("call directory person");

        let mails = hub.call_cockpit_mails(1_700_000_100);
        assert!(mails.participant_chips.is_empty());
        assert_eq!(mails.email.as_deref(), Some("ada@example.com"));
        assert_eq!(mails.items.len(), 1);
        assert_eq!(mails.items[0].message.id, "m1");

        let kal = hub.call_cockpit_kalender(Local::now());
        assert!(kal.participant_chips.is_empty());
        assert_eq!(
            kal.active_participant
                .as_ref()
                .and_then(|p| p.email.as_deref()),
            Some("ada@example.com")
        );
    }

    #[test]
    fn call_cockpit_hangup_clears_selected_participant_and_opened_mail() {
        use xbabel_core::{
            AddressBookEntry, CallEvent, CallMediaSurface, CallTile, MailMessage, Participant,
        };

        let (mut hub, org) = hub_with_active_org_call();
        let tiles = vec![
            CallTile {
                participant: Participant {
                    id: "ada".into(),
                    display_name: "Ada".into(),
                    email: Some("ada@example.com".into()),
                },
            },
            CallTile {
                participant: Participant {
                    id: "linus".into(),
                    display_name: "Linus".into(),
                    email: Some("linus@example.com".into()),
                },
            },
        ];
        hub.apply_call_event(
            org.clone(),
            CallEvent::Media(CallMediaSurface {
                tiles: tiles.clone(),
                shared_screen: None,
            }),
        );
        hub.person_mail_index_mut().ingest_address_book(vec![
            AddressBookEntry {
                source_id: "ab".into(),
                display_name: "Ada".into(),
                emails: vec!["ada@example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
            AddressBookEntry {
                source_id: "ab".into(),
                display_name: "Linus".into(),
                emails: vec!["linus@example.com".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            },
        ]);
        hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
            id: "m-linus".into(),
            source_id: "m".into(),
            context: ContextKind::Work,
            subject: "Linus Mail".into(),
            snippet: "s".into(),
            sent_at_epoch_secs: 1_700_000_000,
            from: vec!["linus@example.com".into()],
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            body: Some("Linus Body".into()),
            attachments: Vec::new(),
        }]);

        assert!(hub.select_cockpit_participant("linus"));
        assert!(hub.toggle_cockpit_mail_open("m-linus"));
        hub.hangup_call(&org).expect("hangup");

        hub.place_call("19:ada_me@unq.gbl.spaces")
            .expect("second call");
        hub.apply_call_event(
            org,
            CallEvent::Media(CallMediaSurface {
                tiles,
                shared_screen: None,
            }),
        );

        let mails = hub.call_cockpit_mails(1_700_000_100);
        assert_eq!(
            mails.active_participant.as_ref().map(|p| p.id.as_str()),
            Some("ada")
        );
        assert!(hub.select_cockpit_participant("linus"));
        let linus_mails = hub.call_cockpit_mails(1_700_000_100);
        assert!(!linus_mails.items[0].expanded);
    }

    #[test]
    fn call_cockpit_mails_reports_empty_notice_when_email_is_known_without_cached_mails() {
        use xbabel_core::{CallEvent, CallMediaSurface, CallTile, Participant};

        let (mut hub, org) = hub_with_active_org_call();
        hub.apply_call_event(
            org,
            CallEvent::Media(CallMediaSurface {
                tiles: vec![CallTile {
                    participant: Participant {
                        id: "ada".into(),
                        display_name: "Ada Lovelace".into(),
                        email: Some("ada@example.com".into()),
                    },
                }],
                shared_screen: None,
            }),
        );

        let de = hub.call_cockpit_mails(1_700_000_100);
        assert!(de.missing_identity_notice.is_none());
        assert!(de.items.is_empty());
        assert_eq!(de.empty_notice.as_deref(), Some("Keine Mails im Cache."));

        hub.resolve_interface_language("en");
        let en = hub.call_cockpit_mails(1_700_000_100);
        assert_eq!(en.empty_notice.as_deref(), Some("No Mails in cache."));
    }

    #[test]
    fn call_strip_labels_follow_interface_language() {
        let (mut hub, _org) = hub_with_active_org_call();
        assert_eq!(
            hub.call_strip_collapse_label(),
            "Teilnehmerleiste einklappen"
        );
        assert_eq!(hub.call_strip_expand_label(), "Teilnehmerleiste ausklappen");
        assert_eq!(hub.call_strip_participants_label(3), "Teilnehmer (3)");

        hub.resolve_interface_language("en");
        assert_eq!(
            hub.call_strip_collapse_label(),
            "Collapse participant strip"
        );
        assert_eq!(hub.call_strip_expand_label(), "Expand participant strip");
        assert_eq!(hub.call_strip_participants_label(3), "Participants (3)");
    }

    #[test]
    fn one_to_one_call_suppresses_participant_chips_and_places_peer_in_panel_titles() {
        use chrono::Local;
        use xbabel_core::{CallEvent, CallMediaSurface, CallTile, Participant};

        let (mut hub, org) = hub_with_active_org_call();
        hub.apply_call_event(
            org.clone(),
            CallEvent::Media(CallMediaSurface {
                tiles: vec![CallTile {
                    participant: Participant {
                        id: "joe".into(),
                        display_name: "Jo Example".into(),
                        email: Some("joe@example.com".into()),
                    },
                }],
                shared_screen: None,
            }),
        );

        let mails = hub.call_cockpit_mails(1_700_000_100);
        let kal = hub.call_cockpit_kalender(Local::now());
        assert!(mails.participant_chips.is_empty());
        assert!(kal.participant_chips.is_empty());

        let view = hub.call_cockpit_view();
        assert_eq!(
            view.right_top.as_ref().map(|p| p.title.as_str()),
            Some("Mails · Jo Example")
        );
        assert_eq!(
            view.right_bottom.as_ref().map(|p| p.title.as_str()),
            Some("Kalender · Jo Example")
        );

        hub.apply_call_event(
            org,
            CallEvent::Media(CallMediaSurface {
                tiles: vec![
                    CallTile {
                        participant: Participant {
                            id: "joe".into(),
                            display_name: "Jo Example".into(),
                            email: Some("joe@example.com".into()),
                        },
                    },
                    CallTile {
                        participant: Participant {
                            id: "ada".into(),
                            display_name: "Ada Lovelace".into(),
                            email: Some("ada@example.com".into()),
                        },
                    },
                ],
                shared_screen: None,
            }),
        );

        let group_mails = hub.call_cockpit_mails(1_700_000_100);
        let group_kal = hub.call_cockpit_kalender(Local::now());
        assert_eq!(group_mails.participant_chips.len(), 2);
        assert_eq!(group_kal.participant_chips.len(), 2);

        let group_view = hub.call_cockpit_view();
        assert_eq!(
            group_view.right_top.as_ref().map(|p| p.title.as_str()),
            Some("Mails")
        );
        assert_eq!(
            group_view.right_bottom.as_ref().map(|p| p.title.as_str()),
            Some("Kalender")
        );
    }

    #[test]
    fn cockpit_panel_collapse_label_is_localized_close_tooltip() {
        let (mut hub, _org) = hub_with_active_org_call();
        hub.resolve_interface_language("de");
        let de = hub.call_cockpit_view();
        assert_eq!(
            de.bottom.as_ref().map(|p| p.collapse_label),
            Some("Schliessen")
        );

        hub.resolve_interface_language("en");
        let en = hub.call_cockpit_view();
        assert_eq!(en.bottom.as_ref().map(|p| p.collapse_label), Some("Close"));
    }
}
