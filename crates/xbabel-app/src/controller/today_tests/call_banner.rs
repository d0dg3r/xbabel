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

fn hub_with_today_reply() -> HubController {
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
    hub.set_section(HubSection::Today);
    hub
}

#[test]
fn incoming_call_banner_sits_over_a_focused_stream_opened_from_today() {
    let mut hub = hub_with_today_reply();
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    assert!(hub.today_companion_visible());

    hub.receive_incoming_call(&AccountId("work".into()), 10);

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );
    assert!(hub.today_companion_visible());
    assert!(
        hub.call_bar().is_some(),
        "incoming Call banner sits over the focused stream opened from Today"
    );
}

#[test]
fn hangup_returns_to_the_focused_stream_the_call_banner_sat_over() {
    let mut hub = hub_with_today_reply();
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.attach_call_provider(Box::new(ReportedCall {
        account_id: AccountId("work".into()),
        state: CallState::RingingIncoming,
    }));
    hub.receive_incoming_call(&AccountId("work".into()), 10);
    hub.answer_call(&AccountId("work".into())).expect("answer");
    hub.hangup_call(&AccountId("work".into())).expect("hangup");

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );
    assert!(hub.today_companion_visible());
}

#[test]
fn reject_returns_to_the_focused_stream_the_call_banner_sat_over() {
    let mut hub = hub_with_today_reply();
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.attach_call_provider(Box::new(ReportedCall {
        account_id: AccountId("work".into()),
        state: CallState::RingingIncoming,
    }));
    hub.receive_incoming_call(&AccountId("work".into()), 10);
    hub.reject_call(&AccountId("work".into())).expect("reject");

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );
    assert!(hub.today_companion_visible());
    assert!(hub.call_bar().is_none());
}

#[test]
fn hangup_after_a_rejected_call_returns_to_the_surface_open_then() {
    let mut hub = hub_with_today_reply();
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.attach_call_provider(Box::new(ReportedCall {
        account_id: AccountId("work".into()),
        state: CallState::RingingIncoming,
    }));
    hub.receive_incoming_call(&AccountId("work".into()), 10);
    hub.reject_call(&AccountId("work".into())).expect("reject");

    hub.set_section(HubSection::Calendar);
    hub.receive_incoming_call(&AccountId("work".into()), 10);
    hub.answer_call(&AccountId("work".into())).expect("answer");
    hub.hangup_call(&AccountId("work".into())).expect("hangup");

    assert_eq!(hub.section(), HubSection::Calendar);
}

#[test]
fn hangup_opens_today_when_nothing_else_was_open() {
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
    hub.attach_call_provider(Box::new(ReportedCall {
        account_id: AccountId("work".into()),
        state: CallState::RingingIncoming,
    }));
    assert_eq!(hub.section(), HubSection::Today);
    assert!(hub.open_thread().is_none());

    hub.receive_incoming_call(&AccountId("work".into()), 10);
    hub.answer_call(&AccountId("work".into())).expect("answer");
    hub.hangup_call(&AccountId("work".into())).expect("hangup");

    assert_eq!(hub.section(), HubSection::Today);
    assert!(hub.open_thread().is_none());
    assert!(!hub.today_companion_visible());
}

#[test]
fn hangup_returns_to_calendar_when_calendar_was_open() {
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
    hub.attach_call_provider(Box::new(ReportedCall {
        account_id: AccountId("work".into()),
        state: CallState::RingingIncoming,
    }));
    hub.set_section(HubSection::Calendar);
    hub.receive_incoming_call(&AccountId("work".into()), 10);
    hub.answer_call(&AccountId("work".into())).expect("answer");
    hub.hangup_call(&AccountId("work".into())).expect("hangup");

    assert_eq!(hub.section(), HubSection::Calendar);
}

#[test]
fn shell_paints_the_call_banner_over_the_focused_today_stream() {
    let center = include_str!("../../ui_calendar/center.rs");
    let calls = include_str!("../../ui_calendar/calls.rs");
    let today = include_str!("../../ui_calendar/today_slot.rs");
    let main = include_str!("../../main.rs");

    assert!(
        calls.contains("pub(crate) fn render_call_banner"),
        "shell test names the call banner chrome"
    );
    assert!(
        center.contains("pub(crate) fn render_center"),
        "shell test names the center surface"
    );
    assert!(
        today.contains("pub(crate) fn render_today"),
        "shell test names the Today surface the banner sits over"
    );
    assert!(
        main.contains(".child(self.render_center(cx))"),
        "shell test names main.rs for the center surface"
    );

    let render_center = center
        .split("pub(crate) fn render_center")
        .nth(1)
        .expect("center surface");
    assert!(
        render_center.contains("self.hub.call_bar()"),
        "center asks the Hub for the call banner over the open surface"
    );
    assert!(
        render_center.contains("self.render_call_banner(cx)"),
        "center paints the call banner chrome over the open surface"
    );
    assert!(
        render_center.contains("HubSection::Today => self")
            && render_center.contains(".render_today("),
        "center paints Today as the surface under the call banner"
    );

    let render_today = today
        .split("pub(crate) fn render_today")
        .nth(1)
        .expect("Today surface");
    assert!(
        render_today.contains("today-focused-stream"),
        "Today paints the focused stream the call banner sits over"
    );
    assert!(
        render_today.contains("today_companion_visible"),
        "Today keeps the focused stream while the call banner sits over it"
    );
}

#[test]
fn remote_end_returns_to_the_focused_stream_the_call_banner_sat_over() {
    let mut hub = hub_with_today_reply();
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.attach_call_provider(Box::new(ReportedCall {
        account_id: AccountId("work".into()),
        state: CallState::RingingIncoming,
    }));
    hub.receive_incoming_call(&AccountId("work".into()), 10);
    hub.answer_call(&AccountId("work".into())).expect("answer");
    hub.apply_call_event(
        AccountId("work".into()),
        xbabel_core::CallEvent::State(CallState::Ended),
    );

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );
    assert!(hub.today_companion_visible());
}

#[test]
fn hub_exposes_the_surface_the_call_banner_sits_over() {
    let mut hub = hub_with_today_reply();
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.receive_incoming_call(&AccountId("work".into()), 10);

    assert_eq!(hub.call_banner_surface(), Some(HubSection::Today));
    assert!(hub.today_companion_visible());
}
