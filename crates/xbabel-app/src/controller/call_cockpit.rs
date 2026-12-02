use super::*;
use xbabel_core::{CockpitSlot, CompanionWidget};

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
        self.call_video_account.as_ref().or_else(|| {
            self.call_banner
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
                collapse_label: "–",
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
        let media_full_width = !has_right_column;
        let media_full_stage = media_full_height && media_full_width;

        let make_pill = |widget: CompanionWidget, base: &'static str| {
            let open = layout.placement(widget).open;
            let unread_count = if widget == CompanionWidget::Chat {
                self.call_chat_unread_count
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
            },
            chat_conversation_id: self.active_call_conversation_id.clone(),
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

    pub fn send_call_chat_text(&mut self, text: &str) -> Result<(), ProviderError> {
        let conversation_id = self
            .active_call_conversation_id
            .clone()
            .ok_or_else(|| ProviderError::new(self.settings_conversation_missing()))?;
        self.send_conversation_text(&conversation_id, text)
    }

    fn cockpit_widget_title(&self, widget: CompanionWidget) -> String {
        match widget {
            CompanionWidget::Chat => match self
                .active_call_conversation_id
                .as_deref()
                .and_then(|id| self.cached_conversations.iter().find(|c| c.id == id))
                .map(|c| c.title.as_str())
            {
                Some(peer) => format!("In-Call-Chat · {peer}"),
                None => "In-Call-Chat".to_string(),
            },
            CompanionWidget::Mails => "Mails".to_string(),
            CompanionWidget::Kalender => "Kalender".to_string(),
        }
    }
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
                    presence: None,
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
    fn default_call_cockpit_mounts_chat_bottom_mails_right_top_kalender_right_bottom_with_live_in_call_chat() {
        let (mut hub, _org) = hub_with_active_org_call();
        let view = hub.call_cockpit_view();

        assert_eq!(
            view.bottom.as_ref().map(|panel| (panel.widget, panel.slot)),
            Some((CompanionWidget::Chat, CockpitSlot::Bottom))
        );
        assert_eq!(
            view.right_top.as_ref().map(|panel| (panel.widget, panel.slot)),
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
        use xbabel_teams::rusty_teams_libs::chatsvc::{EventKind, MessageEvent};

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

        hub.set_cockpit_widget_open(CompanionWidget::Kalender, false)
            .expect("collapse kalender");
        let no_right = hub.call_cockpit_view();
        assert!(!no_right.geometry.has_right_column);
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
        assert!(
            swapped
                .right_top
                .as_ref()
                .expect("right-top")
                .slot_buttons[1]
                .active
        );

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
}
