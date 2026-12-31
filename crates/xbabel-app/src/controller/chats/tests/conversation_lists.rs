//! Chats, Groups, and Channels lists (obsidian-craft-pass-2 ticket 04): row titles, the
//! Channels filter, the Channel row meta, and the Groups rail icon.

use super::*;
use crate::controller::tests::instant_pair::InstantPair;
use crate::surface::LucideIcon;

fn work_hub() -> (HubController, AccountId) {
    let work = AccountId("work".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: work.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    (hub, work)
}

#[test]
fn groups_rail_icon_is_messages_square_and_personen_keep_users() {
    let (hub, _) = work_hub();
    let icon_of = |section: HubSection| {
        hub.area_rail()
            .into_iter()
            .find(|entry| entry.section == section)
            .map(|entry| entry.icon.lucide_icon())
    };
    assert_eq!(
        icon_of(HubSection::Groups),
        Some(LucideIcon::MessagesSquare)
    );
    assert_eq!(icon_of(HubSection::Personen), Some(LucideIcon::Users));
}

fn nameless_group(account_id: &AccountId, id: &str) -> ConversationSummary {
    ConversationSummary {
        kind: ConversationKind::Group,
        title: "  ".into(),
        ..direct_summary(account_id, id, ContextKind::Work, 0)
    }
}

#[test]
fn a_nameless_conversation_without_participants_reads_untitled_chat() {
    let (mut hub, work) = work_hub();
    hub.cached_conversations = vec![nameless_group(&work, "19:empty")];
    hub.set_section(HubSection::Groups);
    hub.set_interface_language(InterfaceLanguage::German)
        .expect("de");
    assert_eq!(hub.group_list_rows()[0].title, "Unbenannter Chat");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("en");
    assert_eq!(hub.group_list_rows()[0].title, "Untitled chat");
}

struct SpokenGroup {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
}

impl ChatProvider for SpokenGroup {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> xbabel_core::SessionHealth {
        xbabel_core::SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
        Ok(self.conversations.clone())
    }

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, xbabel_core::ProviderError> {
        let from = |id: &str, name: &str| ChatLine {
            sender_name: Some(name.into()),
            ..ChatLine::plain(id, "hi")
        };
        let mut own = ChatLine::plain("m4", "hello");
        own.from_self = true;
        own.sender_name = Some("Me".into());
        Ok(vec![
            from("m1", "Ada Lovelace"),
            from("m2", "Ben Ito"),
            from("m3", "Ada Lovelace"),
            own,
        ])
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }
}

#[test]
fn a_nameless_conversation_shows_its_participant_names() {
    let (mut hub, work) = work_hub();
    hub.attach_chat_provider(Box::new(InstantPair::new(SpokenGroup {
        account_id: work.clone(),
        conversations: vec![nameless_group(&work, "19:spoken")],
    })));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Groups);
    hub.open_conversation("19:spoken").expect("open");
    hub.settle_open_history();
    assert_eq!(hub.group_list_rows()[0].title, "Ada Lovelace, Ben Ito");
}

/// Work channels `dev` (3 unread), `ops` (1 unread, mentions Ada), `random`; a Personal `family`.
fn channels_hub() -> HubController {
    let work = AccountId("work".into());
    let personal = AccountId("personal".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: personal.clone(),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let mut ops = channel_summary(&work, "ops", 1);
    ops.latest_line = "@Ada deploy landed".into();
    hub.cached_channels = vec![
        channel_summary(&work, "dev", 3),
        ops,
        channel_summary(&work, "random", 0),
        channel_summary(&personal, "family", 7),
    ];
    hub.set_context_filter(ContextFilter::Work);
    hub.set_section(HubSection::Channels);
    hub
}

#[test]
fn channels_filter_counts_all_unread_and_mentioned_channels_of_the_context() {
    let hub = channels_hub();
    assert!(hub.list_shows_triage());
    assert_eq!(
        hub.chat_triage_counts(),
        ChatTriageCounts {
            all: 3,
            unread: 2,
            mentions: 1,
        }
    );
}

#[test]
fn channels_unread_tab_keeps_only_unread_channels() {
    let mut hub = channels_hub();
    hub.set_chat_triage_tab(ChatTriageTab::Unread);
    assert_eq!(hub.chat_triage_tab(), ChatTriageTab::Unread);
    let ids: Vec<String> = hub
        .channel_list_rows()
        .into_iter()
        .map(|row| row.channel_id)
        .collect();
    assert_eq!(ids, vec!["dev".to_string(), "ops".to_string()]);
}

struct ChannelActivity {
    account_id: AccountId,
    latest_at: i64,
}

impl ChatProvider for ChannelActivity {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> xbabel_core::SessionHealth {
        xbabel_core::SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
        Ok(Vec::new())
    }

    fn latest_message_epoch_secs(&self, _: &str) -> Option<i64> {
        Some(self.latest_at)
    }

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, xbabel_core::ProviderError> {
        Ok(Vec::new())
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }
}

#[test]
fn channel_row_meta_is_the_latest_message_time_not_the_account_label() {
    use chrono::TimeZone;
    let mut hub = channels_hub();
    let at = chrono::Local
        .with_ymd_and_hms(2026, 3, 14, 9, 41, 0)
        .single()
        .expect("09:41 local");
    hub.attach_chat_provider(Box::new(ChannelActivity {
        account_id: AccountId("work".into()),
        latest_at: at.timestamp(),
    }));
    let row = hub.channel_list_rows().into_iter().next().expect("row");
    assert_eq!(row.time, "09:41");
}

const CHAT_LIST_COLUMN: &str = include_str!("../../../ui_calendar/chat_list_column.rs");

#[test]
fn chat_list_column_paints_conversation_rows_through_the_row_card() {
    let rows = CHAT_LIST_COLUMN
        .split("list(chat_list.clone()")
        .nth(1)
        .expect("conversation list");
    assert!(rows.contains("row_card_element("));
    assert!(!rows.contains("obsidian_avatar("));
}

#[test]
fn chat_list_column_paints_channel_rows_as_row_cards_with_squircle_logos() {
    let rows = CHAT_LIST_COLUMN
        .split("channel_rows.into_iter()")
        .nth(1)
        .expect("channel list");
    assert!(rows.contains("row_card_element("));
    assert!(rows.contains("AvatarShape::Squircle"));
    assert!(rows.contains("row.provider_micro_icon"));
    assert!(!rows.contains("size: px(28.)"));
}

#[test]
fn chat_list_column_puts_the_person_search_full_width_in_the_filter_block() {
    let filters = CHAT_LIST_COLUMN
        .split("chat_filter_input")
        .nth(1)
        .expect("filter block")
        .split("chat-conv-scroll")
        .next()
        .expect("filter block body");
    assert!(filters.contains("render_compact_directory_search("));
    let compact = include_str!("../../../ui_calendar/chats.rs")
        .split("fn render_compact_directory_search")
        .nth(1)
        .expect("compact field")
        .split(".child(")
        .next()
        .expect("compact box");
    assert!(compact.contains(".w_full()"));
}

#[test]
fn main_paints_the_rail_icon_the_hub_names() {
    let main = include_str!("../../../main.rs");
    assert!(!main.contains("entry.icon.lucide_icon().asset_path()"));
}

/// Ticket 17: the **Today** unread card uses the list title rule, not a copy.
fn unread_nameless_group(account_id: &AccountId, id: &str) -> ConversationSummary {
    ConversationSummary {
        unread_count: 2,
        ..nameless_group(account_id, id)
    }
}

#[test]
fn today_unread_names_a_nameless_conversation_like_the_groups_list() {
    let (mut hub, work) = work_hub();
    hub.cached_conversations = vec![unread_nameless_group(&work, "19:empty")];
    hub.fixture_today_provider_mention_or_reply(&work, "19:empty");
    hub.set_section(HubSection::Groups);
    for language in [InterfaceLanguage::German, InterfaceLanguage::English] {
        hub.set_interface_language(language).expect("language");
        let today = hub.today_unread_column();
        assert_eq!(today.rows[0].title, hub.group_list_rows()[0].title);
    }
    assert_eq!(hub.today_unread_column().rows[0].title, "Untitled chat");

    let (mut spoken, work) = work_hub();
    spoken.attach_chat_provider(Box::new(InstantPair::new(SpokenGroup {
        account_id: work.clone(),
        conversations: vec![unread_nameless_group(&work, "19:spoken")],
    })));
    spoken.refresh_live_inbox();
    spoken.set_section(HubSection::Groups);
    spoken.open_conversation("19:spoken").expect("open");
    spoken.settle_open_history();
    // Opening marks it read; a new message arrives while the lines are still held.
    for chat in &mut spoken.cached_conversations {
        chat.unread_count = 1;
    }
    spoken.fixture_today_provider_mention_or_reply(&work, "19:spoken");
    let today = spoken.today_unread_column();
    assert_eq!(today.rows[0].title, "Ada Lovelace, Ben Ito");
}

#[test]
fn today_unread_monogram_of_a_nameless_conversation_comes_from_its_title() {
    let (mut hub, work) = work_hub();
    hub.cached_conversations = vec![unread_nameless_group(&work, "19:empty")];
    hub.fixture_today_provider_mention_or_reply(&work, "19:empty");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("en");
    let row = &hub.today_unread_column().rows[0];
    assert!(!row.initials.is_empty());
    assert_eq!(row.initials, crate::surface::monogram(&row.title));
}
