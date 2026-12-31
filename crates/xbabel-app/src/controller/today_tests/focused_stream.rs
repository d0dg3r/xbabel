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

fn hub_with_reply_rows(rows: Vec<ConversationSummary>) -> HubController {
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
        conversations: rows,
    }));
    hub.mark_session_teams_client(&AccountId("work".into()));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Today);
    hub
}

#[test]
fn opening_a_today_reply_row_keeps_the_section_on_today() {
    let mut hub = hub_with_reply_rows(vec![work_direct("ada", "Ada", 1)]);
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );
}

#[test]
fn opening_a_today_reply_row_marks_it_read() {
    let mut hub = hub_with_reply_rows(vec![work_direct("ada", "Ada", 2)]);
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.settle_open_history();

    let unread = hub
        .cached_conversations
        .iter()
        .find(|chat| chat.id == "ada")
        .map(|chat| chat.unread_count);
    assert_eq!(unread, Some(0));
}

#[test]
fn opening_a_today_reply_row_names_account_and_provider_on_the_composer() {
    let mut hub = hub_with_reply_rows(vec![work_direct("ada", "Ada", 1)]);
    hub.resolve_interface_language("de");
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");

    let identity = hub.open_composer_identity().expect("composer identity");
    assert_eq!(identity.prefix, "Antworten als");
    assert_eq!(identity.full_label, "Antworten als Work · Teams Org");
}

#[test]
fn a_stream_opened_from_today_does_not_keep_the_browse_list_beside_it() {
    let mut hub = hub_with_reply_rows(vec![work_direct("ada", "Ada", 1)]);
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");

    assert!(!hub.today_browse_list_beside_stream());
}

#[test]
fn the_today_companion_is_visible_only_when_the_stream_was_opened_from_today() {
    let mut hub = hub_with_reply_rows(vec![
        work_direct("ada", "Ada", 1),
        work_direct("bea", "Bea", 1),
    ]);
    assert!(!hub.today_companion_visible());

    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    assert!(hub.today_companion_visible());

    hub.set_section(HubSection::Chats);
    hub.open_account_conversation(&AccountId("work".into()), "bea")
        .expect("open Bea from browse");
    assert!(!hub.today_companion_visible());
}

#[test]
fn the_today_companion_shows_the_interrupt_and_the_remaining_reply_rows() {
    let mut hub = hub_with_reply_rows(vec![
        work_direct("ada", "Ada", 1),
        work_direct("bea", "Bea", 1),
    ]);
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.settle_open_history();

    assert!(hub.today_companion_visible());
    assert!(matches!(hub.today_slot(now), TodaySlot::Empty));
    let remaining: Vec<String> = hub
        .today_companion_reply_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(remaining, vec!["Bea".to_string()]);
}

#[test]
fn a_click_on_another_companion_reply_row_opens_that_stream() {
    let mut hub = hub_with_reply_rows(vec![
        work_direct("ada", "Ada", 1),
        work_direct("bea", "Bea", 1),
    ]);
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.open_today_unread(&AccountId("work".into()), "bea")
        .expect("open Bea from companion");

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("bea")
    );
    assert!(hub.today_companion_visible());
}

#[test]
fn a_row_that_no_longer_needs_a_reply_leaves_today_and_the_companion() {
    let mut hub = hub_with_reply_rows(vec![
        work_direct("ada", "Ada", 1),
        work_direct("bea", "Bea", 1),
    ]);
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.settle_open_history();

    let today: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    let companion: Vec<String> = hub
        .today_companion_reply_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(today, vec!["Bea".to_string()]);
    assert_eq!(companion, vec!["Bea".to_string()]);
}

#[test]
fn the_stream_inspector_stays_closed_until_ctrl_dot() {
    let mut hub = hub_with_reply_rows(vec![work_direct("ada", "Ada", 1)]);
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");

    assert!(!hub.context_inspector_open());
    assert!(hub.handle_context_inspector_shortcut(true, "."));
    assert!(hub.context_inspector_open());
}

#[test]
fn after_a_send_the_today_stream_stays_open() {
    let mut hub = hub_with_reply_rows(vec![work_direct("ada", "Ada", 1)]);
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.send_open_text("ada", "on my way").expect("send");

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );
    assert!(hub.today_companion_visible());
}

#[test]
fn escape_from_a_stream_opened_on_today_returns_to_today() {
    let mut hub = hub_with_reply_rows(vec![work_direct("ada", "Ada", 1)]);
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.on_today_escape(false);

    assert_eq!(hub.section(), HubSection::Today);
    assert!(hub.open_thread().is_none());
    assert!(!hub.today_companion_visible());
}

#[test]
fn escape_leaves_the_command_palette_alone_while_a_today_stream_is_open() {
    let mut hub = hub_with_reply_rows(vec![work_direct("ada", "Ada", 1)]);
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.on_today_escape(true);

    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );
    assert!(hub.today_companion_visible());
}

#[test]
fn today_view_paints_the_companion_beside_the_stream() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let stream_view = include_str!("../../ui_calendar/chat_thread.rs");
    assert!(
        today_view.contains("pub(crate) fn render_today"),
        "shell test names the Today view"
    );
    assert!(
        stream_view.contains("pub(crate) fn render_chats"),
        "shell test names the stream view"
    );
    let render_today = today_view
        .split("pub(crate) fn render_today")
        .nth(1)
        .expect("Today view");
    assert!(
        render_today.contains("today_companion_visible"),
        "Today view asks the Hub whether the companion is visible"
    );
    assert!(
        render_today.contains("render_today_companion"),
        "Today view paints the companion beside the stream"
    );
    assert!(
        render_today.contains("render_chats"),
        "Today view paints the stream view beside the companion"
    );
}

#[test]
fn stream_view_hides_the_browse_list_beside_a_today_opened_stream() {
    let stream_view = include_str!("../../ui_calendar/chat_thread.rs");
    assert!(
        stream_view.contains("pub(crate) fn render_chats"),
        "shell test names the stream view"
    );
    let render_chats = stream_view
        .split("pub(crate) fn render_chats")
        .nth(1)
        .expect("stream view");
    assert!(
        render_chats.contains("today_browse_list_beside_stream")
            || render_chats.contains("today_companion_visible"),
        "stream view asks the Hub whether the browse list sits beside the stream"
    );
}

#[test]
fn companion_beside_the_stream_paints_the_interrupt_and_remaining_reply_rows() {
    let companion = include_str!("../../ui_calendar/today.rs");
    assert!(
        companion.contains("fn render_today_companion"),
        "shell test names the companion beside the stream"
    );
    let body = companion
        .split("fn render_today_companion")
        .nth(1)
        .expect("companion")
        .split("fn render_today_drafts_preview")
        .next()
        .expect("companion body");
    assert!(
        body.contains("render_today_slot"),
        "companion paints the interrupt band"
    );
    assert!(
        body.contains("render_today_unread") || body.contains("today_companion_reply_rows"),
        "companion paints the remaining reply-needed rows"
    );
    assert!(
        !body.contains("render_chat_list_column") && !body.contains("chat-list-pane"),
        "companion is remaining Today work, not a browse list"
    );
}

#[test]
fn a_companion_reply_row_click_opens_that_stream() {
    let companion = include_str!("../../ui_calendar/today.rs");
    let unread = companion
        .split("fn render_today_unread")
        .nth(1)
        .expect("reply-needed rows")
        .split("fn render_today_companion")
        .next()
        .expect("reply-needed row painter");
    assert!(
        unread.contains("open_today_unread"),
        "a companion reply row opens that stream through the Today open path"
    );
    let body = companion
        .split("fn render_today_companion")
        .nth(1)
        .expect("companion")
        .split("fn render_today_drafts_preview")
        .next()
        .expect("companion body");
    assert!(
        body.contains("render_today_unread") || body.contains("open_today_unread"),
        "companion reply rows use the Today open path"
    );
}

#[test]
fn main_returns_from_a_today_stream_on_escape() {
    let main = include_str!("../../main.rs");
    assert!(
        main.contains("on_today_escape"),
        "shell test names main.rs for Esc"
    );
    let compact: String = main.split_whitespace().collect();
    assert!(
        compact.contains("HubSection::Today") && compact.contains("on_today_escape(false)"),
        "main.rs returns a Today-opened stream to Today on Esc"
    );
    assert!(
        compact.contains("on_today_escape(true)"),
        "main.rs leaves the Command Palette for Esc while it is open"
    );
}

#[test]
fn main_opens_the_stream_inspector_on_ctrl_dot() {
    let main = include_str!("../../main.rs");
    assert!(
        main.contains("handle_context_inspector_shortcut"),
        "shell test names main.rs for Ctrl+."
    );
    let compact: String = main.split_whitespace().collect();
    assert!(
        compact.contains("handle_context_inspector_shortcut")
            && compact.contains("modifiers.control"),
        "main.rs opens the stream inspector on Ctrl+."
    );
}

#[test]
fn opening_a_today_channel_reply_row_keeps_the_section_on_today() {
    let mut hub = hub_with_reply_rows(Vec::new());
    hub.cached_channels.push(ChannelSummary {
        id: "chan-general".into(),
        account_id: AccountId("work".into()),
        title: "General".into(),
        unread_count: 2,
        latest_line: "post".into(),
        team_id: None,
        image: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("work".into()), "chan-general");
    hub.open_today_unread(&AccountId("work".into()), "chan-general")
        .expect("open General");

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("chan-general")
    );
}

#[test]
fn after_a_send_the_today_channel_stream_stays_open() {
    let mut hub = hub_with_reply_rows(Vec::new());
    hub.cached_channels.push(ChannelSummary {
        id: "chan-general".into(),
        account_id: AccountId("work".into()),
        title: "General".into(),
        unread_count: 2,
        latest_line: "post".into(),
        team_id: None,
        image: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("work".into()), "chan-general");
    hub.open_today_unread(&AccountId("work".into()), "chan-general")
        .expect("open General");
    hub.send_open_text("chan-general", "on my way")
        .expect("send");

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("chan-general")
    );
    assert!(hub.today_companion_visible());
}
