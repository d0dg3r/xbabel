use super::*;

struct BrowseChat {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
}

impl ChatProvider for BrowseChat {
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

fn work_row(id: &str, title: &str, kind: ConversationKind) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind,
        title: title.into(),
        unread_count: 1,
        latest_line: "ping".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

fn hub_with_browse_rows() -> HubController {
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
    hub.attach_blocking_chat_provider(Box::new(BrowseChat {
        account_id: AccountId("work".into()),
        conversations: vec![
            work_row("ada", "Ada", ConversationKind::Direct),
            work_row("crew", "Crew", ConversationKind::Group),
        ],
    }));
    hub.mark_session_teams_client(&AccountId("work".into()));
    hub.refresh_live_inbox();
    hub.cached_channels.push(ChannelSummary {
        id: "chan-general".into(),
        account_id: AccountId("work".into()),
        title: "General".into(),
        unread_count: 2,
        latest_line: "post".into(),
        team_id: None,
        image: None,
    });
    hub
}

#[test]
fn chats_groups_and_channels_stay_three_browse_lists() {
    let mut hub = hub_with_browse_rows();

    hub.set_section(HubSection::Chats);
    let chats: Vec<String> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(chats, vec!["Ada".to_string()]);

    hub.set_section(HubSection::Groups);
    let groups: Vec<String> = hub
        .group_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(groups, vec!["Crew".to_string()]);

    hub.set_section(HubSection::Channels);
    let channels: Vec<String> = hub
        .channel_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(channels, vec!["General".to_string()]);
}

#[test]
fn each_browse_list_keeps_its_own_remembered_conversation_or_channel() {
    let mut hub = hub_with_browse_rows();

    hub.set_section(HubSection::Chats);
    hub.open_account_conversation(&AccountId("work".into()), "ada")
        .expect("open Ada");
    hub.set_section(HubSection::Groups);
    hub.open_account_conversation(&AccountId("work".into()), "crew")
        .expect("open Crew");
    hub.set_section(HubSection::Channels);
    hub.open_account_channel(&AccountId("work".into()), "chan-general")
        .expect("open General");

    hub.set_section(HubSection::Chats);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );

    hub.set_section(HubSection::Groups);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("crew")
    );

    hub.set_section(HubSection::Channels);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("chan-general")
    );
}

#[test]
fn each_browse_list_keeps_its_own_filter() {
    let mut hub = hub_with_browse_rows();

    hub.set_section(HubSection::Chats);
    hub.set_chat_filter_query("ada");
    hub.set_section(HubSection::Groups);
    hub.set_chat_filter_query("crew");
    hub.set_section(HubSection::Channels);
    hub.set_chat_filter_query("gen");

    hub.set_section(HubSection::Chats);
    assert_eq!(hub.chat_filter_query(), "ada");
    hub.set_section(HubSection::Groups);
    assert_eq!(hub.chat_filter_query(), "crew");
    hub.set_section(HubSection::Channels);
    assert_eq!(hub.chat_filter_query(), "gen");
}

#[test]
fn each_browse_list_keeps_its_own_triage() {
    let mut hub = hub_with_browse_rows();

    hub.set_section(HubSection::Chats);
    hub.set_chat_triage_tab(ChatTriageTab::Unread);
    hub.set_section(HubSection::Groups);
    hub.set_chat_triage_tab(ChatTriageTab::Mentions);
    hub.set_section(HubSection::Channels);
    hub.set_chat_triage_tab(ChatTriageTab::Unread);

    hub.set_section(HubSection::Chats);
    assert_eq!(hub.chat_triage_tab(), ChatTriageTab::Unread);
    hub.set_section(HubSection::Groups);
    assert_eq!(hub.chat_triage_tab(), ChatTriageTab::Mentions);
    hub.set_section(HubSection::Channels);
    assert_eq!(hub.chat_triage_tab(), ChatTriageTab::Unread);
}

#[test]
fn opening_a_browse_list_row_keeps_that_list_beside_the_stream() {
    let mut hub = hub_with_browse_rows();
    hub.set_section(HubSection::Chats);
    hub.open_account_conversation(&AccountId("work".into()), "ada")
        .expect("open Ada from Chats");

    assert_eq!(hub.section(), HubSection::Chats);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );
    assert!(hub.today_browse_list_beside_stream());
    assert!(!hub.today_companion_visible());
}

#[test]
fn stream_view_keeps_the_browse_list_beside_a_browse_opened_stream() {
    let browse_list_view = include_str!("../../ui_calendar/chat_list_column.rs");
    let stream_view = include_str!("../../ui_calendar/chat_thread.rs");
    let center = include_str!("../../ui_calendar/center.rs");
    assert!(
        browse_list_view.contains("pub(super) fn render_chat_list_column"),
        "shell test names the browse list view"
    );
    assert!(
        stream_view.contains("pub(crate) fn render_chats"),
        "shell test names the stream view"
    );
    assert!(
        center.contains("HubSection::Chats => self.render_chats")
            && center.contains("HubSection::Groups => self.render_chats")
            && center.contains("HubSection::Channels => self.render_chats"),
        "center paints Chats, Groups, and Channels through the stream view"
    );
    let render_chats = stream_view
        .split("pub(crate) fn render_chats")
        .nth(1)
        .expect("stream view");
    assert!(
        render_chats.contains("render_chat_list_column"),
        "stream view paints the browse list"
    );
    assert!(
        render_chats.contains("today_browse_list_beside_stream"),
        "stream view asks the Hub whether the browse list sits beside the stream"
    );
}

#[test]
fn escape_from_a_stream_opened_on_a_browse_list_returns_to_that_list() {
    let mut hub = hub_with_browse_rows();
    hub.set_section(HubSection::Chats);
    hub.open_account_conversation(&AccountId("work".into()), "ada")
        .expect("open Ada from Chats");
    hub.on_today_escape(false);

    assert_eq!(hub.section(), HubSection::Chats);
    assert!(hub.open_thread().is_none());
    assert_ne!(hub.section(), HubSection::Today);
}

#[test]
fn main_returns_from_a_browse_opened_stream_on_escape() {
    let main = include_str!("../../main.rs");
    assert!(
        main.contains("on_today_escape"),
        "shell test names main.rs for Esc"
    );
    let compact: String = main.split_whitespace().collect();
    assert!(
        compact.contains("on_today_escape(false)"),
        "main.rs returns a browse-opened stream on Esc"
    );
    assert!(
        !compact.contains("escape\"&&this.hub.section()==HubSection::Today"),
        "main.rs does not limit Esc to Today, so a browse-opened stream returns to that list"
    );
}

#[test]
fn opening_a_browse_row_after_a_today_stream_hides_the_companion() {
    let mut hub = hub_with_browse_rows();
    hub.set_section(HubSection::Today);
    hub.open_today_unread(&AccountId("work".into()), "ada")
        .expect("open Ada from Today");
    assert!(hub.today_companion_visible());

    hub.set_section(HubSection::Chats);
    hub.open_account_conversation(&AccountId("work".into()), "ada")
        .expect("open Ada from Chats");

    assert_eq!(hub.section(), HubSection::Chats);
    assert!(hub.today_browse_list_beside_stream());
    assert!(!hub.today_companion_visible());
    assert!(!hub.conversation_stream().opened_from_today());
}

#[test]
fn calls_browse_stays_for_history_dial_and_speed_dial() {
    let mut hub = hub_with_browse_rows();
    hub.set_section(HubSection::Calls);
    hub.save_speed_dial("sip:ada@example.test", &AccountId("work".into()))
        .expect("save SpeedDial");

    assert_eq!(hub.section(), HubSection::Calls);
    assert!(hub.call_history().is_empty());
    let saved: Vec<String> = hub
        .speed_dials()
        .into_iter()
        .map(|row| row.target)
        .collect();
    assert_eq!(saved, vec!["sip:ada@example.test".to_string()]);
    assert_eq!(hub.dial_place_label(), "Anrufen");
}

#[test]
fn calls_view_paints_history_dial_and_speed_dial() {
    let center = include_str!("../../ui_calendar/center.rs");
    let calls_view = include_str!("../../ui_calendar/calls.rs");
    assert!(
        center.contains("HubSection::Calls => self.render_calls"),
        "center paints the Calls browse surface"
    );
    assert!(
        calls_view.contains("pub(crate) fn render_calls"),
        "shell test names the Calls view"
    );
    let render_calls = calls_view
        .split("pub(crate) fn render_calls")
        .nth(1)
        .expect("Calls view");
    assert!(
        render_calls.contains("render_call_history"),
        "Calls browse paints history"
    );
    assert!(
        render_calls.contains("render_call_card"),
        "Calls browse paints dial"
    );
    assert!(
        render_calls.contains("render_speed_dial_card"),
        "Calls browse paints SpeedDial"
    );
}

#[test]
fn opening_a_groups_row_keeps_the_groups_list_beside_the_stream() {
    let mut hub = hub_with_browse_rows();
    hub.set_section(HubSection::Groups);
    hub.open_account_conversation(&AccountId("work".into()), "crew")
        .expect("open Crew from Groups");

    assert_eq!(hub.section(), HubSection::Groups);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("crew")
    );
    assert!(hub.today_browse_list_beside_stream());
    assert!(!hub.today_companion_visible());
}

#[test]
fn opening_a_channel_row_keeps_the_channels_list_beside_the_stream() {
    let mut hub = hub_with_browse_rows();
    hub.set_section(HubSection::Channels);
    hub.open_account_channel(&AccountId("work".into()), "chan-general")
        .expect("open General from Channels");

    assert_eq!(hub.section(), HubSection::Channels);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("chan-general")
    );
    assert!(hub.today_browse_list_beside_stream());
    assert!(!hub.today_companion_visible());
    assert!(!hub.conversation_stream().opened_from_today());
}

#[test]
fn escape_from_a_groups_stream_returns_to_groups() {
    let mut hub = hub_with_browse_rows();
    hub.set_section(HubSection::Groups);
    hub.open_account_conversation(&AccountId("work".into()), "crew")
        .expect("open Crew from Groups");
    hub.on_today_escape(false);

    assert_eq!(hub.section(), HubSection::Groups);
    assert!(hub.open_thread().is_none());
}

#[test]
fn escape_from_a_channel_stream_returns_to_channels() {
    let mut hub = hub_with_browse_rows();
    hub.set_section(HubSection::Channels);
    hub.open_account_channel(&AccountId("work".into()), "chan-general")
        .expect("open General from Channels");
    hub.on_today_escape(false);

    assert_eq!(hub.section(), HubSection::Channels);
    assert!(hub.open_thread().is_none());
}

#[test]
fn escape_leaves_the_command_palette_alone_while_a_browse_stream_is_open() {
    let mut hub = hub_with_browse_rows();
    hub.set_section(HubSection::Chats);
    hub.open_account_conversation(&AccountId("work".into()), "ada")
        .expect("open Ada from Chats");
    hub.on_today_escape(true);

    assert_eq!(hub.section(), HubSection::Chats);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );
}

#[test]
fn escape_leaves_an_open_new_chat_card_for_the_browse_list() {
    let mut hub = hub_with_browse_rows();
    hub.set_section(HubSection::Chats);
    hub.open_account_conversation(&AccountId("work".into()), "ada")
        .expect("open Ada from Chats");
    hub.begin_neuer_chat();

    assert!(!hub.on_today_escape(false));
    assert!(hub.neuer_chat_card_open());
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("ada")
    );
}
