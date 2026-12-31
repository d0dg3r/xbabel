use super::*;

struct ReplyChat {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
}

impl ChatProvider for ReplyChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(self.conversations.clone())
    }

    fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(Vec::new())
    }

    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

fn work_direct(id: &str, title: &str, unread: u32) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: title.into(),
        unread_count: unread,
        latest_line: "ping".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

fn hub_with_reply_row() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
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
    hub.attach_blocking_chat_provider(Box::new(ReplyChat {
        account_id: AccountId("work".into()),
        conversations: vec![work_direct("ada", "Ada", 1)],
    }));
    hub.mark_session_teams_client(&AccountId("work".into()));
    hub.refresh_live_inbox();
    hub
}

#[test]
fn a_desktop_chat_notice_click_opens_the_same_focused_stream_as_the_today_row() {
    let mut hub = hub_with_reply_row();
    hub.set_section(HubSection::Calendar);

    hub.open_desktop_chat_notice(&AccountId("work".into()), "ada")
        .expect("open Ada from the chat notice");

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );
    assert!(hub.today_companion_visible());
}

#[test]
fn a_reminder_notice_click_opens_today_and_that_unified_event() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    hub.set_section(HubSection::Calendar);

    hub.open_desktop_reminder_notice("planung");

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.selected_event().map(|event| event.id.as_str()),
        Some("planung")
    );
}

#[test]
fn a_call_notice_click_does_not_change_section() {
    let mut hub = hub_with_reply_row();
    hub.set_section(HubSection::Calendar);
    hub.receive_incoming_call(&AccountId("work".into()), 10);

    hub.open_desktop_call_notice();

    assert_eq!(hub.section(), HubSection::Calendar);
    assert!(hub.call_banner().is_some());
}

#[test]
fn quiet_hours_still_keep_a_desktop_chat_notice_off() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work".into()),
            display_name: "Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    config.work_quiet_hours.enabled = true;
    config.work_quiet_hours.active_start_hour = 8;
    config.work_quiet_hours.active_end_hour = 18;
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_blocking_chat_provider(Box::new(ReplyChat {
        account_id: AccountId("work".into()),
        conversations: vec![work_direct("ada", "Ada", 1)],
    }));
    hub.mark_session_teams_client(&AccountId("work".into()));
    hub.refresh_live_inbox();

    let alert = hub.note_new_message("ada", 22);

    assert!(alert.badge);
    assert!(!alert.desktop);
}

#[test]
fn a_desktop_chat_notice_names_the_conversation_the_click_opens() {
    let mut hub = hub_with_reply_row();
    let _ = hub.take_message_alerts();
    hub.attach_blocking_chat_provider(Box::new(ReplyChat {
        account_id: AccountId("work".into()),
        conversations: vec![work_direct("ada", "Ada", 2)],
    }));
    hub.refresh_live_inbox();

    let alerts = hub.take_message_alerts();
    let alert = alerts
        .iter()
        .find(|alert| alert.desktop)
        .expect("desktop chat notice");

    assert_eq!(
        alert.account_id.as_ref().map(|id| id.0.as_str()),
        Some("work")
    );
    assert_eq!(alert.conversation_id.as_deref(), Some("ada"));
}

#[test]
fn shell_notice_click_path_calls_the_hub_open_methods() {
    let stage = include_str!("../../ui_stage.rs");
    let tick = include_str!("../../hub_tick.rs");
    let notices = include_str!("../../desktop_notices.rs");
    let shell = format!("{stage}{tick}{notices}");

    assert!(
        shell.contains("wait_for_action") || shell.contains("wait_for_response"),
        "shell waits for a desktop notice click"
    );
    assert!(
        shell.contains("open_desktop_chat_notice"),
        "shell chat notice click opens the focused stream through the Hub"
    );
    assert!(
        shell.contains("open_desktop_reminder_notice"),
        "shell reminder notice click opens Today and the UnifiedEvent through the Hub"
    );
    assert!(
        shell.contains("open_desktop_call_notice"),
        "shell Call notice click leaves the section through the Hub"
    );
}
