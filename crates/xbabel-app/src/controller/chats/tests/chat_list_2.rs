use super::*;

#[test]
fn chats_and_groups_keep_separate_triage_and_channels_keep_a_filter_without_triage() {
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
    let row = |id: &str, kind: ConversationKind, title: &str, unread: u32, latest: &str| {
        ConversationSummary {
            id: id.into(),
            account_id: work.clone(),
            context: ContextKind::Work,
            kind,
            title: title.into(),
            unread_count: unread,
            latest_line: latest.into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }
    };
    hub.cached_conversations = vec![
        row("ada", ConversationKind::Direct, "Ada", 2, "@joe ship"),
        row("ben", ConversationKind::Direct, "Ben", 0, "hello"),
        row("fam", ConversationKind::Group, "Family", 4, "@joe dinner"),
        row("quiet", ConversationKind::Group, "Quiet", 0, "ok"),
    ];
    hub.cached_channels = vec![
        ChannelSummary {
            id: "ops".into(),
            account_id: work.clone(),
            title: "Ops".into(),
            unread_count: 1,
            latest_line: "Deploy".into(),
            team_id: None,
            image: None,
        },
        ChannelSummary {
            id: "random".into(),
            account_id: work,
            title: "Random".into(),
            unread_count: 0,
            latest_line: "Noise".into(),
            team_id: None,
            image: None,
        },
    ];

    hub.set_section(HubSection::Chats);
    hub.set_chat_filter_query("ada");
    hub.set_chat_triage_tab(ChatTriageTab::Unread);
    assert!(hub.list_shows_triage());
    assert_eq!(
        hub.chat_triage_counts(),
        ChatTriageCounts {
            all: 1,
            unread: 1,
            mentions: 1,
        }
    );
    assert_eq!(
        hub.chat_list_rows()
            .into_iter()
            .map(|row| row.conversation_id)
            .collect::<Vec<_>>(),
        vec!["ada".to_string()]
    );

    hub.set_section(HubSection::Groups);
    assert!(hub.list_shows_triage());
    assert_eq!(hub.chat_filter_query(), "");
    assert_eq!(hub.chat_triage_tab(), ChatTriageTab::All);
    assert_eq!(
        hub.chat_triage_counts(),
        ChatTriageCounts {
            all: 2,
            unread: 1,
            mentions: 1,
        }
    );
    hub.set_chat_filter_query("qui");
    hub.set_chat_triage_tab(ChatTriageTab::Mentions);
    assert_eq!(
        hub.chat_triage_counts(),
        ChatTriageCounts {
            all: 1,
            unread: 0,
            mentions: 0,
        }
    );

    hub.set_section(HubSection::Channels);
    assert!(!hub.list_shows_triage());
    assert_eq!(hub.chat_filter_query(), "");
    hub.set_chat_filter_query("ops");
    hub.set_chat_triage_tab(ChatTriageTab::Mentions);
    assert_eq!(
        hub.channel_list_rows()
            .into_iter()
            .map(|row| row.channel_id)
            .collect::<Vec<_>>(),
        vec!["ops".to_string()]
    );

    hub.set_section(HubSection::Chats);
    assert!(hub.list_shows_triage());
    assert_eq!(hub.chat_filter_query(), "ada");
    assert_eq!(hub.chat_triage_tab(), ChatTriageTab::Unread);
    assert_eq!(
        hub.chat_list_rows()
            .into_iter()
            .map(|row| row.conversation_id)
            .collect::<Vec<_>>(),
        vec!["ada".to_string()]
    );

    hub.set_section(HubSection::Groups);
    assert_eq!(hub.chat_filter_query(), "qui");
    assert_eq!(hub.chat_triage_tab(), ChatTriageTab::Mentions);

    hub.set_section(HubSection::Channels);
    assert!(!hub.list_shows_triage());
    assert_eq!(hub.chat_filter_query(), "ops");
    assert_eq!(hub.chat_triage_tab(), ChatTriageTab::All);
}

#[test]
fn list_heading_and_filter_placeholder_name_the_active_icon() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

    hub.set_section(HubSection::Chats);
    assert_eq!(hub.list_pane_heading(), "Chats");
    assert_eq!(hub.list_filter_placeholder(), "Chats filtern…");

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    assert_eq!(hub.list_pane_heading(), "Chats");
    assert_eq!(hub.list_filter_placeholder(), "Filter chats…");

    hub.set_section(HubSection::Groups);
    assert_eq!(hub.list_pane_heading(), "Groups");
    assert_eq!(hub.list_filter_placeholder(), "Filter groups…");

    hub.set_interface_language(InterfaceLanguage::German)
        .expect("german");
    assert_eq!(hub.list_pane_heading(), "Gruppen");
    assert_eq!(hub.list_filter_placeholder(), "Gruppen filtern…");

    hub.set_section(HubSection::Channels);
    assert_eq!(hub.list_pane_heading(), "Kanäle");
    assert_eq!(hub.list_filter_placeholder(), "Kanäle filtern…");

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    assert_eq!(hub.list_pane_heading(), "Channels");
    assert_eq!(hub.list_filter_placeholder(), "Filter channels…");
}

#[test]
fn chat_list_row_marks_a_meeting_chat() {
    let org = AccountId("teams:org:1".into());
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
    hub.attach_chat_provider(Box::new(ListedConversations {
        account_id: org.clone(),
        conversations: vec![ConversationSummary {
            id: "19:meet@thread.v2".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::MeetingChat,
            title: "Sprint".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
        image: None,
        latest_at: None,
    }));
    hub.refresh_live_inbox();

    let row = hub.group_list_rows().into_iter().next().expect("row");
    assert_eq!(row.meeting_label.as_deref(), Some("Meeting"));
}

#[test]
fn chat_list_row_exposes_initials_from_the_title() {
    let org = AccountId("teams:org:1".into());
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
    hub.attach_chat_provider(Box::new(ListedConversations {
        account_id: org.clone(),
        conversations: vec![ConversationSummary {
            id: "ada".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
        image: None,
        latest_at: None,
    }));
    hub.refresh_live_inbox();

    let row = hub.chat_list_rows().into_iter().next().expect("row");
    assert_eq!(row.initials, "AL");
}

#[test]
fn chat_list_row_has_no_image_when_the_provider_supplied_none() {
    let org = AccountId("teams:org:1".into());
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
    hub.attach_chat_provider(Box::new(ListedConversations {
        account_id: org.clone(),
        conversations: vec![ConversationSummary {
            id: "ada".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
        image: None,
        latest_at: None,
    }));
    hub.refresh_live_inbox();

    let row = hub.chat_list_rows().into_iter().next().expect("row");
    assert_eq!(row.image, None);
}

#[test]
fn chat_list_row_exposes_an_image_the_provider_already_supplied() {
    let org = AccountId("teams:org:1".into());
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
    hub.attach_chat_provider(Box::new(ListedConversations {
        account_id: org.clone(),
        conversations: vec![ConversationSummary {
            id: "ada".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
        image: Some("https://cdn.example/ada.png".into()),
        latest_at: None,
    }));
    hub.refresh_live_inbox();

    let row = hub.group_list_rows().into_iter().next().expect("row");
    assert_eq!(row.image.as_deref(), Some("https://cdn.example/ada.png"));
}

#[test]
fn chat_list_row_previews_a_code_block_by_its_language_name() {
    let org = AccountId("teams:org:1".into());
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
    let raw = "```rust\nfn main() {}\n```\n";
    hub.attach_chat_provider(Box::new(ListedConversations {
        account_id: org.clone(),
        conversations: vec![ConversationSummary {
            id: "ada".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: raw.into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@example.com".into()),
            direct_participant_id: None,
        }],
        image: None,
        latest_at: None,
    }));
    hub.refresh_live_inbox();

    let row = hub.chat_list_rows().into_iter().next().expect("row");
    assert_eq!(row.preview, "rust");
}

#[test]
fn chat_list_row_previews_a_code_block_without_a_language_as_the_catalog_label() {
    let org = AccountId("teams:org:1".into());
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
    let raw = "```\nprint(1)\n```\n";
    hub.attach_chat_provider(Box::new(ListedConversations {
        account_id: org.clone(),
        conversations: vec![ConversationSummary {
            id: "ada".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: raw.into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
        image: None,
        latest_at: None,
    }));
    hub.refresh_live_inbox();

    let row = hub.chat_list_rows().into_iter().next().expect("row");
    assert_eq!(row.preview, "Codeblock");
    assert!(!row.preview.contains("print(1)"));
    assert!(!row.preview.contains("```"));
}

#[test]
fn chat_list_row_exposes_the_time_of_the_latest_message() {
    let org = AccountId("teams:org:1".into());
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
    let at = chrono::Local
        .with_ymd_and_hms(2026, 3, 14, 14, 5, 0)
        .single()
        .expect("14:05 local");
    hub.attach_chat_provider(Box::new(ListedConversations {
        account_id: org.clone(),
        conversations: vec![ConversationSummary {
            id: "ada".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@example.com".into()),
            direct_participant_id: None,
        }],
        image: None,
        latest_at: Some(at.timestamp()),
    }));
    hub.refresh_live_inbox();

    let row = hub.chat_list_rows().into_iter().next().expect("row");
    assert_eq!(row.time, "14:05");
}

#[test]
fn chat_triage_tabs_filter_by_unread_and_mentions_with_live_counts() {
    let work = AccountId("teams:org:1".into());
    let personal = AccountId("matrix:home:1".into());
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
    hub.cached_conversations = vec![
        ConversationSummary {
            id: "c1".into(),
            account_id: work.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Anna Berg".into(),
            unread_count: 2,
            latest_line: "@joe bitte prüfen".into(),
            latest_from_self: false,
            presence: Some(PresenceStatus::Available),
            direct_participant_email: Some("anna@acme.test".into()),
            direct_participant_id: None,
        },
        ConversationSummary {
            id: "c2".into(),
            account_id: work.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ben Klein".into(),
            unread_count: 1,
            latest_line: "Mail an ben@acme.test raus".into(),
            latest_from_self: false,
            presence: Some(PresenceStatus::Busy),
            direct_participant_email: Some("ben@acme.test".into()),
            direct_participant_id: None,
        },
        ConversationSummary {
            id: "c3".into(),
            account_id: personal,
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Clara Privat".into(),
            unread_count: 0,
            latest_line: "Bis heute Abend".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
    ];

    assert_eq!(hub.chat_triage_tab(), ChatTriageTab::All);
    assert_eq!(
        hub.chat_triage_counts(),
        ChatTriageCounts {
            all: 3,
            unread: 2,
            mentions: 1,
        }
    );

    hub.set_chat_triage_tab(ChatTriageTab::Unread);
    let unread_ids: Vec<String> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.conversation_id)
        .collect();
    assert_eq!(unread_ids, vec!["c1", "c2"]);

    hub.set_chat_triage_tab(ChatTriageTab::Mentions);
    let mention_ids: Vec<String> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.conversation_id)
        .collect();
    assert_eq!(mention_ids, vec!["c1"]);

    hub.set_context_filter(ContextFilter::Personal);
    assert_eq!(
        hub.chat_triage_counts(),
        ChatTriageCounts {
            all: 1,
            unread: 0,
            mentions: 0,
        }
    );
}

#[test]
fn chat_inline_filter_query_narrows_rows_and_triage_counts() {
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
    hub.cached_conversations = vec![
        ConversationSummary {
            id: "c1".into(),
            account_id: work.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Anna Berg".into(),
            unread_count: 2,
            latest_line: "@joe Release-Checklist fertig".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("anna@acme.test".into()),
            direct_participant_id: None,
        },
        ConversationSummary {
            id: "c2".into(),
            account_id: work,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ben Klein".into(),
            unread_count: 1,
            latest_line: "Kaffee um 14 Uhr?".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ben@acme.test".into()),
            direct_participant_id: None,
        },
    ];

    hub.set_chat_filter_query("  anna ");
    assert_eq!(hub.chat_filter_query(), "  anna ");
    assert_eq!(
        hub.chat_triage_counts(),
        ChatTriageCounts {
            all: 1,
            unread: 1,
            mentions: 1,
        }
    );
    let ids: Vec<String> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.conversation_id)
        .collect();
    assert_eq!(ids, vec!["c1"]);

    hub.set_chat_filter_query("kaffee");
    let ids: Vec<String> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.conversation_id)
        .collect();
    assert_eq!(ids, vec!["c2"]);
}

#[test]
fn chat_jk_stepping_moves_selection_and_wraps_over_filtered_list() {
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
    hub.set_section(HubSection::Chats);
    hub.cached_conversations = vec![
        ConversationSummary {
            id: "c1".into(),
            account_id: work.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Anna".into(),
            unread_count: 1,
            latest_line: "Hallo".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
        ConversationSummary {
            id: "c2".into(),
            account_id: work.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ben".into(),
            unread_count: 0,
            latest_line: "Read".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
        ConversationSummary {
            id: "c3".into(),
            account_id: work,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Clara".into(),
            unread_count: 2,
            latest_line: "Neu".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
    ];

    hub.set_chat_triage_tab(ChatTriageTab::Unread);
    assert_eq!(hub.selected_conversation_id(), None);

    assert!(hub.step_chat_selection_by_key("j", false));
    assert_eq!(hub.selected_conversation_id(), Some("c1"));

    assert!(hub.step_chat_selection_by_key("j", false));
    assert_eq!(hub.selected_conversation_id(), Some("c3"));

    // Wraps from end back to start.
    assert!(hub.step_chat_selection_by_key("j", false));
    assert_eq!(hub.selected_conversation_id(), Some("c1"));

    // Wraps from start back to end.
    assert!(hub.step_chat_selection_by_key("k", false));
    assert_eq!(hub.selected_conversation_id(), Some("c3"));
}

#[test]
fn j_and_k_move_the_groups_list_and_skip_a_direct() {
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
    let row = |id: &str, kind: ConversationKind, title: &str| ConversationSummary {
        id: id.into(),
        account_id: work.clone(),
        context: ContextKind::Work,
        kind,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    hub.cached_conversations
        .push(row("ada", ConversationKind::Direct, "Ada"));
    hub.cached_conversations
        .push(row("fam", ConversationKind::Group, "Family"));
    hub.cached_conversations
        .push(row("ops", ConversationKind::Group, "Ops"));
    hub.set_section(HubSection::Groups);

    assert!(hub.step_chat_selection_by_key("j", false));
    assert_eq!(hub.selected_conversation_id(), Some("fam"));

    assert!(hub.step_chat_selection_by_key("j", false));
    assert_eq!(hub.selected_conversation_id(), Some("ops"));

    assert!(hub.step_chat_selection_by_key("k", false));
    assert_eq!(hub.selected_conversation_id(), Some("fam"));
}

#[test]
fn j_and_k_move_channel_rows() {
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
    hub.cached_conversations.push(ConversationSummary {
        id: "ada".into(),
        account_id: work.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.cached_channels.push(ChannelSummary {
        id: "general".into(),
        account_id: work.clone(),
        title: "General".into(),
        unread_count: 1,
        latest_line: "Hello".into(),
        team_id: None,
        image: None,
    });
    hub.cached_channels.push(ChannelSummary {
        id: "ops".into(),
        account_id: work,
        title: "Ops".into(),
        unread_count: 0,
        latest_line: "Deploy".into(),
        team_id: None,
        image: None,
    });
    hub.set_section(HubSection::Channels);

    assert!(hub.step_chat_selection_by_key("j", false));
    assert_eq!(hub.selected_conversation_id(), Some("general"));
    let marked: Vec<bool> = hub
        .channel_list_rows()
        .into_iter()
        .map(|row| row.selected)
        .collect();
    assert_eq!(marked, vec![true, false]);

    assert!(hub.step_chat_selection_by_key("j", false));
    assert_eq!(hub.selected_conversation_id(), Some("ops"));

    assert!(hub.step_chat_selection_by_key("k", false));
    assert_eq!(hub.selected_conversation_id(), Some("general"));
}

#[test]
fn opening_a_channel_selects_that_row_for_j_and_k() {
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
    let channel = |id: &str, title: &str| ChannelSummary {
        id: id.into(),
        account_id: work.clone(),
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        team_id: None,
        image: None,
    };
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected_with_channels(
            work.clone(),
            vec![ConversationSummary {
                id: "ada".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
            vec![
                channel("general", "General"),
                channel("ops", "Ops"),
                channel("random", "Random"),
            ],
        )
        .with_conversation_messages("ada", vec![ChatLine::plain("m-ada", "hi")], 1)
        .with_conversation_messages("ops", vec![ChatLine::plain("m-ops", "notes")], 2),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub.open_conversation("ada").expect("select a Conversation");
    hub.set_section(HubSection::Channels);
    hub.open_channel("ops").expect("open Ops");

    assert!(hub.step_chat_selection_by_key("j", false));
    assert_eq!(hub.selected_conversation_id(), Some("random"));
}

#[test]
fn ctrl_dot_follows_an_open_channel() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Channels);
    hub.open_thread = Some(OpenThread {
        conversation_id: "ops".into(),
        lines: Vec::new(),
    });

    assert!(hub.context_inspector_open());
    assert!(hub.handle_context_inspector_shortcut(true, "."));
    assert!(!hub.context_inspector_open());
}

#[test]
fn person_card_follows_an_open_channel() {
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
    hub.cached_channels.push(ChannelSummary {
        id: "ops".into(),
        account_id: work,
        title: "Ops".into(),
        unread_count: 0,
        latest_line: "Deploy".into(),
        team_id: None,
        image: None,
    });
    hub.open_thread = Some(OpenThread {
        conversation_id: "ops".into(),
        lines: Vec::new(),
    });
    hub.set_section(HubSection::Channels);

    hub.open_person_sheet_for_open_conversation(1_700_000_000);

    let card = hub.person_sheet().expect("person card");
    assert_eq!(card.display_name, "Ops");
}

#[test]
fn j_and_k_ignore_a_focused_input_and_an_empty_channel_list() {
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
    hub.cached_conversations.push(ConversationSummary {
        id: "fam".into(),
        account_id: work,
        context: ContextKind::Work,
        kind: ConversationKind::Group,
        title: "Family".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.set_section(HubSection::Groups);
    assert!(!hub.step_chat_selection_by_key("j", true));
    assert_eq!(hub.selected_conversation_id(), None);

    hub.set_section(HubSection::Channels);
    assert!(!hub.step_chat_selection_by_key("k", false));
    assert_eq!(hub.selected_conversation_id(), None);
}
