use super::*;

#[test]
fn chats_unread_sum_is_direct_and_bot_in_the_active_context() {
    use xbabel_core::ConversationKind;

    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(chat_summary(
        "ada",
        "work",
        ContextKind::Work,
        ConversationKind::Direct,
        "Ada",
        2,
        "",
    ));
    hub.cached_conversations.push(chat_summary(
        "bot",
        "work",
        ContextKind::Work,
        ConversationKind::Bot,
        "Bot",
        1,
        "",
    ));
    hub.cached_conversations.push(chat_summary(
        "family",
        "work",
        ContextKind::Work,
        ConversationKind::Group,
        "Family",
        9,
        "",
    ));
    hub.cached_conversations.push(chat_summary(
        "home",
        "personal",
        ContextKind::Personal,
        ConversationKind::Direct,
        "Home",
        4,
        "",
    ));
    hub.set_context_filter(ContextFilter::Work);
    let channels: &[(ContextKind, u32)] = &[];

    assert_eq!(
        hub.stream
            .unread_sum(HubSection::Chats, &hub.cached_conversations, channels),
        3
    );
}

#[test]
fn chats_badge_sums_unread_on_its_rows_in_the_active_context() {
    use xbabel_core::{ConversationKind, ConversationSummary};

    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let account = AccountId("work".into());
    let chat = |id: &str, context, kind, unread| ConversationSummary {
        id: id.into(),
        account_id: account.clone(),
        context,
        kind,
        title: id.into(),
        unread_count: unread,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    hub.cached_conversations
        .push(chat("ada", ContextKind::Work, ConversationKind::Direct, 2));
    hub.cached_conversations
        .push(chat("bot", ContextKind::Work, ConversationKind::Bot, 1));
    hub.cached_conversations.push(chat(
        "family",
        ContextKind::Work,
        ConversationKind::Group,
        9,
    ));
    hub.cached_conversations.push(chat(
        "home",
        ContextKind::Personal,
        ConversationKind::Direct,
        4,
    ));
    hub.set_context_filter(ContextFilter::Work);

    let chats = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Chats)
        .expect("chats rail");
    assert_eq!(chats.unread_count, Some(3));
}

#[test]
fn groups_unread_sum_is_group_and_meeting_chat_in_the_active_context() {
    use xbabel_core::ConversationKind;

    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(chat_summary(
        "family",
        "work",
        ContextKind::Work,
        ConversationKind::Group,
        "Family",
        2,
        "",
    ));
    hub.cached_conversations.push(chat_summary(
        "sprint",
        "work",
        ContextKind::Work,
        ConversationKind::MeetingChat,
        "Sprint",
        3,
        "",
    ));
    hub.cached_conversations.push(chat_summary(
        "ada",
        "work",
        ContextKind::Work,
        ConversationKind::Direct,
        "Ada",
        8,
        "",
    ));
    hub.cached_conversations.push(chat_summary(
        "home",
        "personal",
        ContextKind::Personal,
        ConversationKind::Group,
        "Home",
        4,
        "",
    ));
    hub.set_context_filter(ContextFilter::Work);
    let channels: &[(ContextKind, u32)] = &[];

    assert_eq!(
        hub.stream
            .unread_sum(HubSection::Groups, &hub.cached_conversations, channels),
        5
    );
}

#[test]
fn groups_badge_sums_unread_on_its_rows_in_the_active_context() {
    use xbabel_core::{ConversationKind, ConversationSummary};

    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let account = AccountId("work".into());
    let chat = |id: &str, context, kind, unread| ConversationSummary {
        id: id.into(),
        account_id: account.clone(),
        context,
        kind,
        title: id.into(),
        unread_count: unread,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    hub.cached_conversations.push(chat(
        "family",
        ContextKind::Work,
        ConversationKind::Group,
        2,
    ));
    hub.cached_conversations.push(chat(
        "sprint",
        ContextKind::Work,
        ConversationKind::MeetingChat,
        3,
    ));
    hub.cached_conversations
        .push(chat("ada", ContextKind::Work, ConversationKind::Direct, 8));
    hub.cached_conversations.push(chat(
        "home",
        ContextKind::Personal,
        ConversationKind::Group,
        4,
    ));
    hub.set_context_filter(ContextFilter::Work);

    let groups = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Groups)
        .expect("groups rail");
    assert_eq!(groups.unread_count, Some(5));
}

#[test]
fn channels_unread_sum_follows_the_active_context() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_context_filter(ContextFilter::Work);
    let channels = [
        (ContextKind::Work, 2u32),
        (ContextKind::Work, 3),
        (ContextKind::Personal, 9),
    ];

    assert_eq!(
        hub.stream.unread_sum(
            HubSection::Channels,
            &[] as &[ConversationSummary],
            &channels
        ),
        5
    );
}

#[test]
fn tray_unread_rows_add_conversations_and_channels_across_every_context() {
    use xbabel_core::ChannelSummary;

    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_context_filter(ContextFilter::Work);
    hub.cached_conversations.push(chat_summary(
        "ada",
        "work",
        ContextKind::Work,
        ConversationKind::Direct,
        "Ada",
        4,
        "",
    ));
    hub.cached_conversations.push(chat_summary(
        "mia",
        "personal",
        ContextKind::Personal,
        ConversationKind::Direct,
        "Mia",
        100,
        "",
    ));
    hub.cached_conversations.push(chat_summary(
        "bob",
        "work",
        ContextKind::Work,
        ConversationKind::Direct,
        "Bob",
        0,
        "",
    ));
    hub.cached_channels.push(ChannelSummary {
        id: "ops".into(),
        account_id: AccountId("work".into()),
        title: "ops".into(),
        unread_count: 2,
        latest_line: String::new(),
        team_id: None,
        image: None,
    });
    hub.cached_channels.push(ChannelSummary {
        id: "family".into(),
        account_id: AccountId("personal".into()),
        title: "family".into(),
        unread_count: 0,
        latest_line: String::new(),
        team_id: None,
        image: None,
    });

    assert_eq!(
        hub.stream
            .tray_unread_rows(&hub.cached_conversations, &hub.cached_channels),
        3
    );
}

#[test]
fn channels_badge_sums_unread_in_the_active_context() {
    use xbabel_core::ChannelSummary;

    let store = SqliteHubStore::open_in_memory().expect("open store");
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
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let channel = |account: &AccountId, id: &str, unread| ChannelSummary {
        id: id.into(),
        account_id: account.clone(),
        title: id.into(),
        unread_count: unread,
        latest_line: String::new(),
        team_id: None,
        image: None,
    };
    hub.cached_channels.push(channel(&work, "ops", 2));
    hub.cached_channels.push(channel(&work, "eng", 3));
    hub.cached_channels.push(channel(&personal, "family", 9));
    hub.set_context_filter(ContextFilter::Work);

    let channels = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Channels)
        .expect("channels rail");
    assert_eq!(channels.unread_count, Some(5));
}

#[test]
fn channels_badge_is_absent_when_its_unread_sum_is_zero() {
    use xbabel_core::ChannelSummary;

    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_channels.push(ChannelSummary {
        id: "ops".into(),
        account_id: AccountId("work".into()),
        title: "Ops".into(),
        unread_count: 0,
        latest_line: String::new(),
        team_id: None,
        image: None,
    });

    let channels = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Channels)
        .expect("channels rail");
    assert_eq!(channels.unread_count, None);
}

#[test]
fn channels_icon_stays_when_the_active_context_has_no_channel() {
    use xbabel_core::ChannelSummary;

    let store = SqliteHubStore::open_in_memory().expect("open store");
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
                id: personal,
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.cached_channels.push(ChannelSummary {
        id: "ops".into(),
        account_id: work,
        title: "Ops".into(),
        unread_count: 4,
        latest_line: String::new(),
        team_id: None,
        image: None,
    });
    hub.set_context_filter(ContextFilter::Personal);

    let channels = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Channels)
        .expect("channels rail");
    assert_eq!(channels.unread_count, None);
}

#[test]
fn groups_badge_is_absent_when_its_unread_sum_is_zero() {
    use xbabel_core::{ConversationKind, ConversationSummary};

    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "family".into(),
        account_id: AccountId("work".into()),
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

    let groups = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Groups)
        .expect("groups rail");
    assert_eq!(groups.unread_count, None);
}

#[test]
fn chats_icon_unread_count_is_present_only_when_greater_than_zero() {
    use xbabel_core::{ConversationKind, ConversationSummary};

    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let chats = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Chats)
        .expect("chats rail");
    assert_eq!(chats.unread_count, None);
    assert_eq!(chats.hover_name, "Chats");

    hub.cached_conversations.push(ConversationSummary {
        id: "ada".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 2,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.cached_conversations.push(ConversationSummary {
        id: "bob".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Bob".into(),
        unread_count: 3,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    let chats = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Chats)
        .expect("chats rail");
    assert_eq!(chats.unread_count, Some(5));
    assert_eq!(chats.hover_name, "Chats");
}

#[test]
fn chats_row_shows_direct_participant_email_from_the_provider() {
    use xbabel_core::{ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let mut ada = chat_summary(
        "ada",
        "teams:org:1",
        ContextKind::Work,
        ConversationKind::Direct,
        "Ada",
        2,
        "Ship the hub",
    );
    ada.direct_participant_email = Some("ada@example.com".into());
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![ada]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();

    let ada = hub
        .visible_conversations()
        .into_iter()
        .find(|chat| chat.id == "ada")
        .expect("ada")
        .clone();
    assert_eq!(
        HubController::direct_participant_email_line(&ada).as_deref(),
        Some("ada@example.com")
    );
}

#[test]
fn chats_group_row_omits_the_address_line() {
    use xbabel_core::{ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let mut team = chat_summary(
        "team",
        "teams:org:1",
        ContextKind::Work,
        ConversationKind::Group,
        "Team",
        1,
        "standup",
    );
    team.direct_participant_email = Some("group@example.com".into());
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![team]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();

    let team = hub
        .visible_conversations()
        .into_iter()
        .find(|chat| chat.id == "team")
        .expect("team")
        .clone();
    assert_eq!(HubController::direct_participant_email_line(&team), None);
}

#[test]
fn chats_direct_without_email_omits_the_address_line() {
    use xbabel_core::{ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            1,
            "ping",
        )]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();

    let ada = hub
        .visible_conversations()
        .into_iter()
        .find(|chat| chat.id == "ada")
        .expect("ada")
        .clone();
    assert_eq!(HubController::direct_participant_email_line(&ada), None);
}

#[test]
fn chats_account_badge_stays_the_own_account_name() {
    use xbabel_core::{ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let mut ada = chat_summary(
        "ada",
        "teams:org:1",
        ContextKind::Work,
        ConversationKind::Direct,
        "Ada",
        2,
        "Ship the hub",
    );
    ada.direct_participant_email = Some("ada@example.com".into());
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![ada]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();

    let chat = hub
        .visible_conversations()
        .into_iter()
        .find(|chat| chat.id == "ada")
        .expect("ada");
    assert_eq!(hub.account_display_name(&chat.account_id), "Work");
}

#[test]
fn sixth_unread_conversation_omits_the_all_chats_action() {
    use xbabel_core::{ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let conversations = ["F", "E", "D", "C", "B", "A"]
        .into_iter()
        .map(|title| {
            chat_summary(
                title,
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                title,
                1,
                "zeile",
            )
        })
        .collect();
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(conversations),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    assert!(!hub.today_unread_column().show_all_chats);
    assert_eq!(hub.section(), HubSection::Today);
}

#[test]
fn five_or_fewer_unread_conversations_omit_the_all_chats_action() {
    use xbabel_core::{ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let conversations = ["E", "D", "C", "B", "A"]
        .into_iter()
        .map(|title| {
            chat_summary(
                title,
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                title,
                1,
                "zeile",
            )
        })
        .collect();
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(conversations),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    assert!(!hub.today_unread_column().show_all_chats);
}

#[test]
fn a_meeting_chat_names_groups() {
    use xbabel_core::ConversationKind;

    assert_eq!(
        stream::Stream::icon_for(ConversationKind::MeetingChat),
        HubSection::Groups
    );
}

#[test]
fn a_group_names_groups() {
    use xbabel_core::ConversationKind;

    assert_eq!(
        stream::Stream::icon_for(ConversationKind::Group),
        HubSection::Groups
    );
}

#[test]
fn a_direct_names_chats() {
    use xbabel_core::ConversationKind;

    assert_eq!(
        stream::Stream::icon_for(ConversationKind::Direct),
        HubSection::Chats
    );
}

#[test]
fn choosing_an_unread_row_opens_chats_on_that_conversation() {
    use xbabel_core::{ChatLine, ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![
            chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                2,
                "hi",
            ),
            chat_summary(
                "bea",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Bea",
                1,
                "yo",
            ),
        ]),
        messages: Ok(vec![ChatLine {
            id: "m1".into(),
            body: "latest page".into(),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
        }]),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    let column = hub.today_unread_column();
    let bea = column
        .rows
        .iter()
        .find(|row| row.title == "Bea")
        .expect("bea row");
    hub.open_today_unread(&bea.conversation_id)
        .expect("open bea");
    assert_eq!(hub.section(), HubSection::Chats);
    assert_eq!(
        hub.open_thread()
            .map(|thread| thread.conversation_id.as_str()),
        Some("bea")
    );
}

#[test]
fn org_channels_list_beside_conversations_with_badge_and_empty_in_personal_context() {
    use xbabel_core::{ChannelSummary, ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("teams-personal".into()),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    let store = SqliteHubStore::open(&path).expect("open store");
    let mut hub = HubController::boot(config.clone(), Box::new(store)).expect("boot");

    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected_with_channels(
        AccountId("teams-org".into()),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: AccountId("teams-org".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 1,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
        vec![ChannelSummary {
            id: "19:channel-general@thread.tacv2".into(),
            account_id: AccountId("teams-org".into()),
            title: "General".into(),
            unread_count: 3,
            latest_line: "stand-up notes".into(),
            team_id: None,
            image: None,
        }],
    ));
    hub.refresh_live_inbox();

    assert_eq!(
        hub.account_display_name(&AccountId("teams-org".into())),
        "Arbeit"
    );
    assert!(
        hub.visible_conversations()
            .iter()
            .all(|chat| chat.id != "19:channel-general@thread.tacv2"),
        "Channel must not appear in the Conversation inbox"
    );

    let channels = hub.visible_channels();
    assert_eq!(channels.len(), 1);
    assert_eq!(channels[0].id, "19:channel-general@thread.tacv2");
    assert_eq!(channels[0].title, "General");
    assert_eq!(
        hub.account_display_name(&channels[0].account_id),
        "Arbeit",
        "Channel row uses the Account badge"
    );

    hub.set_context_filter(ContextFilter::Work);
    assert_eq!(hub.visible_channels().len(), 1);
    hub.set_context_filter(ContextFilter::Personal);
    assert!(
        hub.visible_channels().is_empty(),
        "Personal Context keeps the Channel list empty"
    );
    hub.set_context_filter(ContextFilter::All);
    assert_eq!(hub.visible_channels().len(), 1);

    drop(hub);
    let store = SqliteHubStore::open(&path).expect("reopen store");
    let hub = HubController::boot(config, Box::new(store)).expect("reboot");
    assert_eq!(
        hub.visible_channels()
            .iter()
            .map(|channel| channel.title.as_str())
            .collect::<Vec<_>>(),
        vec!["General"],
        "Org Channel summaries appear from cache at boot"
    );
}

#[test]
fn org_library_chat_refresh_caches_conversation_summaries() {
    use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: AccountId("teams-org".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 2,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    ));
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams-personal".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![ConversationSummary {
            id: "chat-family".into(),
            account_id: AccountId("teams-personal".into()),
            context: ContextKind::Personal,
            kind: ConversationKind::Group,
            title: "Family".into(),
            unread_count: 0,
            latest_line: "Dinner?".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();

    assert_eq!(
        hub.account_display_name(&AccountId("teams-org".into())),
        "Arbeit"
    );
    let all = hub.visible_conversations();
    assert_eq!(
        all.iter()
            .map(|chat| (
                chat.title.as_str(),
                chat.unread_count,
                chat.latest_line.as_str()
            ))
            .collect::<Vec<_>>(),
        vec![
            ("Ada Lovelace", 2, "Ship the hub"),
            ("Family", 0, "Dinner?"),
        ]
    );
}

#[test]
fn org_library_chat_context_filter_hides_foreign_rows() {
    use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: AccountId("teams-org".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 2,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    ));
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams-personal".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![ConversationSummary {
            id: "chat-family".into(),
            account_id: AccountId("teams-personal".into()),
            context: ContextKind::Personal,
            kind: ConversationKind::Group,
            title: "Family".into(),
            unread_count: 0,
            latest_line: "Dinner?".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();

    hub.set_context_filter(ContextFilter::Work);
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada Lovelace"]
    );
    hub.set_context_filter(ContextFilter::Personal);
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Family"]
    );
}
