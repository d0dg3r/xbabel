use super::*;

#[test]
fn typed_query_places_a_direct_after_the_event_and_before_the_command() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-sync".into(),
            title: "Sync Retro".into(),
            start_epoch_secs: 30_000,
            end_epoch_secs: 33_600,
            source_accounts: vec![AccountId("work-teams".into())],
            ..UnifiedEvent::default()
        })
        .expect("event");
    store
        .upsert_conversation(&ConversationSummary {
            id: "chat-sync".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Sync with Ada".into(),
            unread_count: 1,
            latest_line: "notes".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@arbeit.example".into()),
            direct_participant_id: None,
        })
        .expect("conversation");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("sync").expect("palette");
    let labels: Vec<&str> = hits
        .iter()
        .map(|item| match item {
            PaletteItem::Event { title, .. } => title.as_str(),
            PaletteItem::Conversation { title, .. } => title.as_str(),
            PaletteItem::Channel { title, .. } => title.as_str(),
            PaletteItem::Person { title, .. } => title.as_str(),
            PaletteItem::Command { label, .. } => label,
        })
        .collect();
    assert_eq!(
        labels,
        vec!["Sync Retro", "Sync with Ada", "Kalender jetzt syncen"]
    );
}

#[test]
fn typed_query_lists_a_group() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "chat-family".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "Family dinner".into(),
            unread_count: 0,
            latest_line: "Sunday?".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("group");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("family").expect("palette");
    assert!(hits.iter().any(|item| matches!(
        item,
        PaletteItem::Conversation { title, .. } if title == "Family dinner"
    )));
}

#[test]
fn typed_query_lists_a_bot() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "chat-bot".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Bot,
            title: "Deploy bot".into(),
            unread_count: 1,
            latest_line: "Build finished".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("bot");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("deploy").expect("palette");
    assert!(hits.iter().any(|item| matches!(
        item,
        PaletteItem::Conversation { title, .. } if title == "Deploy bot"
    )));
}

#[test]
fn typed_query_lists_a_meeting_chat() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "meet-chat".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::MeetingChat,
            title: "Sprint meeting".into(),
            unread_count: 1,
            latest_line: "notes".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("meeting chat");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("sprint").expect("palette");
    assert!(hits.iter().any(|item| matches!(
        item,
        PaletteItem::Conversation { title, .. } if title == "Sprint meeting"
    )));
}

#[test]
fn typed_query_skips_a_hidden_conversation() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let org = AccountId("teams-org".into());
    let row = |id: &str, title: &str| ConversationSummary {
        id: id.into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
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
    let rows = vec![
        row("19:ada@unq.gbl.spaces", "Ada"),
        row("19:hide@unq.gbl.spaces", "Secret notes"),
    ];
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org, rows).with_list_flags(vec![(
            "19:hide@unq.gbl.spaces".into(),
            false,
            false,
            true,
        )]),
    );
    hub.refresh_live_inbox();
    let hits = hub.search_palette("secret").expect("palette");
    assert!(
        hits.iter()
            .all(|item| !matches!(item, PaletteItem::Conversation { .. })),
        "hidden conversation stays out of the palette"
    );
}

#[test]
fn typed_query_matches_a_direct_on_participant_email() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "chat-ada".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: "notes".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@arbeit.example".into()),
            direct_participant_id: None,
        })
        .expect("direct");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("arbeit.example").expect("palette");
    assert!(hits.iter().any(|item| matches!(
        item,
        PaletteItem::Conversation { title, .. } if title == "Ada Lovelace"
    )));
}

#[test]
fn typed_query_matches_title_words_in_any_order() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "chat-anna".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Anna Meier".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("direct");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("Meier Anna").expect("palette");
    assert!(hits.iter().any(|item| matches!(
        item,
        PaletteItem::Conversation { title, .. } if title == "Anna Meier"
    )));
}

#[test]
fn typed_query_matches_when_title_and_direct_email_split_the_words() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "chat-ada".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@arbeit.example".into()),
            direct_participant_id: None,
        })
        .expect("direct");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("Lovelace arbeit").expect("palette");
    assert!(hits.iter().any(|item| matches!(
        item,
        PaletteItem::Conversation { title, .. } if title == "Ada Lovelace"
    )));
}

#[test]
fn typed_query_ranks_equal_then_prefix_then_contains() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    for (id, title) in [
        ("chat-contains", "Aaa sync notes"),
        ("chat-equal", "Sync"),
        ("chat-prefix", "Sync extra"),
    ] {
        store
            .upsert_conversation(&ConversationSummary {
                id: id.into(),
                account_id: AccountId("work-teams".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: title.into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("conversation");
    }
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("sync").expect("palette");
    let titles: Vec<&str> = hits
        .iter()
        .filter_map(|item| match item {
            PaletteItem::Conversation { title, .. } => Some(title.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(titles, ["Sync", "Sync extra", "Aaa sync notes"]);
}

#[test]
fn typed_query_keeps_at_most_eight_conversations() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    for index in 1..=9 {
        store
            .upsert_conversation(&ConversationSummary {
                id: format!("chat-{index}"),
                account_id: AccountId("work-teams".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: format!("Note sync {index}"),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("conversation");
    }
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("sync").expect("palette");
    let titles: Vec<&str> = hits
        .iter()
        .filter_map(|item| match item {
            PaletteItem::Conversation { title, .. } => Some(title.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        titles,
        [
            "Note sync 1",
            "Note sync 2",
            "Note sync 3",
            "Note sync 4",
            "Note sync 5",
            "Note sync 6",
            "Note sync 7",
            "Note sync 8",
        ]
    );
}

#[test]
fn typed_query_labels_a_direct_with_email_hub_and_chat_badge() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "chat-ada".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 4,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@arbeit.example".into()),
            direct_participant_id: None,
        })
        .expect("direct");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("ada").expect("palette");
    let row = hits.iter().find_map(|item| match item {
        PaletteItem::Conversation {
            title,
            subtitle,
            badge,
            ..
        } if title == "Ada Lovelace" => Some((subtitle.as_str(), *badge)),
        _ => None,
    });
    assert_eq!(row, Some(("ada@arbeit.example · Arbeit", "Chat")));
}

#[test]
fn typed_query_labels_a_group_with_the_hub_and_gruppe_badge() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "chat-family".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "Family dinner".into(),
            unread_count: 2,
            latest_line: "Sunday".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ignored@arbeit.example".into()),
            direct_participant_id: None,
        })
        .expect("group");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("family").expect("palette");
    let row = hits.iter().find_map(|item| match item {
        PaletteItem::Conversation {
            title,
            subtitle,
            badge,
            ..
        } if title == "Family dinner" => Some((subtitle.as_str(), *badge)),
        _ => None,
    });
    assert_eq!(row, Some(("Arbeit", "Gruppe")));
}

#[test]
fn english_palette_labels_a_group_group() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "chat-family".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "Family dinner".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("group");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let hits = hub.search_palette("family").expect("palette");
    let badge = hits.iter().find_map(|item| match item {
        PaletteItem::Conversation { title, badge, .. } if title == "Family dinner" => Some(*badge),
        _ => None,
    });
    assert_eq!(badge, Some("Group"));
}

#[test]
fn typed_query_labels_a_bot_bot() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "chat-bot".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Bot,
            title: "Deploy bot".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("bot");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("deploy").expect("palette");
    let badge = hits.iter().find_map(|item| match item {
        PaletteItem::Conversation { title, badge, .. } if title == "Deploy bot" => Some(*badge),
        _ => None,
    });
    assert_eq!(badge, Some("Bot"));
}

#[test]
fn typed_query_labels_a_meeting_chat_meeting_chat() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "meet-chat".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::MeetingChat,
            title: "Sprint meeting".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("meeting chat");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("sprint").expect("palette");
    let badge = hits.iter().find_map(|item| match item {
        PaletteItem::Conversation { title, badge, .. } if title == "Sprint meeting" => Some(*badge),
        _ => None,
    });
    assert_eq!(badge, Some("Meeting-Chat"));
}

#[test]
fn english_palette_labels_a_meeting_chat_meeting_chat() {
    use xbabel_core::ConversationKind;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "meet-chat".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::MeetingChat,
            title: "Sprint meeting".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .expect("meeting chat");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let hits = hub.search_palette("sprint").expect("palette");
    let badge = hits.iter().find_map(|item| match item {
        PaletteItem::Conversation { title, badge, .. } if title == "Sprint meeting" => Some(*badge),
        _ => None,
    });
    assert_eq!(badge, Some("Meeting chat"));
}

#[test]
fn choosing_a_visible_direct_opens_it_on_chats_and_marks_it_read() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let org = AccountId("teams-org".into());
    let conversation_id = "19:ada_me@unq.gbl.spaces";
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
            org,
            vec![ConversationSummary {
                id: conversation_id.into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 2,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: Some("ada@arbeit.example".into()),
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages(conversation_id, Vec::new(), 1_700_000_000_000),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Calendar);
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| {
            matches!(
                item,
                PaletteItem::Conversation { title, .. } if title == "Ada Lovelace"
            )
        })
        .expect("direct hit");
    hub.execute_palette_item(&item, 1_700_000_000)
        .expect("open");
    hub.settle_open_history();
    let unread = hub
        .cached_conversations
        .iter()
        .find(|chat| chat.id == conversation_id)
        .expect("cached")
        .unread_count;
    assert_eq!(
        (hub.section(), hub.selected_conversation_id(), unread),
        (HubSection::Chats, Some(conversation_id), 0)
    );
}

#[test]
fn choosing_a_group_clears_only_the_groups_filter_and_triage() {
    use super::super::chats::ChatTriageTab;
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let org = AccountId("teams-org".into());
    let conversation_id = "19:family@unq.gbl.spaces";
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
            org,
            vec![ConversationSummary {
                id: conversation_id.into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Group,
                title: "Family dinner".into(),
                unread_count: 1,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages(conversation_id, Vec::new(), 1_700_000_000_000),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub.set_chat_filter_query("ada");
    hub.set_chat_triage_tab(ChatTriageTab::Unread);
    hub.set_section(HubSection::Groups);
    hub.set_chat_filter_query("dinner");
    hub.set_chat_triage_tab(ChatTriageTab::Mentions);
    hub.set_section(HubSection::Calendar);
    let item = hub
        .search_palette("family")
        .expect("palette")
        .into_iter()
        .find(|item| {
            matches!(
                item,
                PaletteItem::Conversation { title, .. } if title == "Family dinner"
            )
        })
        .expect("group hit");
    hub.execute_palette_item(&item, 1_700_000_000)
        .expect("open");
    assert_eq!(
        (
            hub.section(),
            hub.conversation_stream().filter_of(HubSection::Groups),
            hub.groups_triage_tab,
            hub.conversation_stream().filter_of(HubSection::Chats),
            hub.chat_triage_tab,
        ),
        (
            HubSection::Groups,
            "",
            ChatTriageTab::All,
            "ada",
            ChatTriageTab::Unread,
        )
    );
}

#[test]
fn choosing_a_conversation_outside_the_context_keeps_the_section_and_filters() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let org = AccountId("teams-org".into());
    let conversation_id = "19:ada_me@unq.gbl.spaces";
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
            org,
            vec![ConversationSummary {
                id: conversation_id.into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 1,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages(conversation_id, Vec::new(), 1_700_000_000_000),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub.set_chat_filter_query("ada");
    hub.set_section(HubSection::Calendar);
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Conversation { .. }))
        .expect("direct hit");
    hub.set_context_filter(ContextFilter::Personal);
    let err = hub
        .execute_palette_item(&item, 1_700_000_000)
        .expect_err("no longer eligible");
    assert_eq!(
        (
            err.to_string(),
            hub.section(),
            hub.conversation_stream().filter_of(HubSection::Chats),
        ),
        (
            "Der Eintrag ist in diesem Kontext nicht mehr sichtbar.".to_string(),
            HubSection::Calendar,
            "ada",
        )
    );
}
