use super::*;

fn hub_with_mixed_unread() -> HubController {
    let work = AccountId("teams:org:1".into());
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
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let row = |id: &str, kind: ConversationKind, unread: u32| ConversationSummary {
        id: id.into(),
        account_id: work.clone(),
        context: ContextKind::Work,
        kind,
        title: id.into(),
        unread_count: unread,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    hub.cached_conversations = vec![
        row("ada", ConversationKind::Direct, 2),
        row("ben", ConversationKind::Direct, 5),
        row("cyd", ConversationKind::Direct, 0),
        row("fam", ConversationKind::Group, 4),
        row("quiet", ConversationKind::Group, 0),
    ];
    let channel = |id: &str, unread: u32| ChannelSummary {
        id: id.into(),
        account_id: work.clone(),
        title: id.into(),
        unread_count: unread,
        latest_line: String::new(),
        team_id: None,
        image: None,
    };
    hub.cached_channels = vec![channel("ops", 1), channel("dev", 3), channel("random", 0)];
    hub
}

#[test]
fn chat_list_header_names_the_section_icon() {
    use crate::surface::LucideIcon;

    let mut hub = hub_with_mixed_unread();
    for (section, icon) in [
        (HubSection::Chats, LucideIcon::MessageSquare),
        (HubSection::Groups, LucideIcon::MessagesSquare),
        (HubSection::Channels, LucideIcon::Hash),
    ] {
        hub.set_section(section);
        assert_eq!(hub.chat_list_header().icon, icon, "{section:?}");
    }
}

#[test]
fn chat_list_header_counts_unread_rows_of_the_open_section_only() {
    let mut hub = hub_with_mixed_unread();
    hub.set_section(HubSection::Chats);
    assert_eq!(hub.chat_list_header().unread_rows, 2);
    hub.set_section(HubSection::Groups);
    assert_eq!(hub.chat_list_header().unread_rows, 1);
    hub.set_section(HubSection::Channels);
    assert_eq!(hub.chat_list_header().unread_rows, 2);
}

fn rail_badge(hub: &HubController, section: HubSection) -> Option<u32> {
    hub.area_rail()
        .into_iter()
        .find(|entry| entry.section == section)
        .expect("rail entry")
        .unread_count
}

#[test]
fn chats_rail_badge_equals_the_chats_header_count() {
    let mut hub = hub_with_mixed_unread();
    hub.set_section(HubSection::Chats);
    assert_eq!(hub.chat_list_header().unread_rows, 2);
    assert_eq!(rail_badge(&hub, HubSection::Chats), Some(2));
}

#[test]
fn groups_rail_badge_equals_the_groups_header_count() {
    let mut hub = hub_with_mixed_unread();
    hub.set_section(HubSection::Groups);
    assert_eq!(hub.chat_list_header().unread_rows, 1);
    assert_eq!(rail_badge(&hub, HubSection::Groups), Some(1));
}

#[test]
fn channels_rail_badge_equals_the_channels_header_count() {
    let mut hub = hub_with_mixed_unread();
    hub.set_section(HubSection::Channels);
    assert_eq!(hub.chat_list_header().unread_rows, 2);
    assert_eq!(rail_badge(&hub, HubSection::Channels), Some(2));
}

#[test]
fn calls_rail_entry_carries_no_badge_beside_unread_rows() {
    let hub = hub_with_mixed_unread();
    assert_eq!(rail_badge(&hub, HubSection::Calls), None);
}
