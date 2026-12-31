use super::*;

#[test]
fn unread_group_without_provider_mention_or_reply_stays_off_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "team".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Group,
        title: "Team".into(),
        unread_count: 3,
        latest_line: "standup".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert!(
        titles.is_empty(),
        "unread Group without a Provider mention or reply flag stays off Today, got {titles:?}"
    );
}

#[test]
fn unread_group_without_provider_flag_still_counts_on_the_groups_browse_list() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "team".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Group,
        title: "Team".into(),
        unread_count: 3,
        latest_line: "standup".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.set_section(HubSection::Groups);

    let rows = hub.group_list_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].title, "Team");
    assert_eq!(rows[0].unread_count, 3);
}

#[test]
fn unread_meeting_chat_without_provider_mention_or_reply_stays_off_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "sprint".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::MeetingChat,
        title: "Sprint".into(),
        unread_count: 1,
        latest_line: "notes".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert!(
        titles.is_empty(),
        "unread MeetingChat without a Provider mention or reply flag stays off Today, got {titles:?}"
    );
}

#[test]
fn unread_meeting_chat_without_provider_flag_still_counts_on_the_groups_browse_list() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "sprint".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::MeetingChat,
        title: "Sprint".into(),
        unread_count: 1,
        latest_line: "notes".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.set_section(HubSection::Groups);

    let rows = hub.group_list_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].title, "Sprint");
    assert_eq!(rows[0].unread_count, 1);
}

#[test]
fn unread_channel_without_provider_mention_or_reply_stays_off_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_channels.push(ChannelSummary {
        id: "chan-general".into(),
        account_id: AccountId("work".into()),
        title: "General".into(),
        unread_count: 9,
        latest_line: "post".into(),
        team_id: None,
        image: None,
    });

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert!(
        titles.is_empty(),
        "unread Channel without a Provider mention or reply flag stays off Today, got {titles:?}"
    );
}

#[test]
fn unread_channel_without_provider_flag_still_counts_on_the_channels_browse_list() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(
        HubConfig {
            accounts: vec![AccountConfig {
                id: AccountId("work".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        },
        Box::new(store),
    )
    .expect("boot");
    hub.cached_channels.push(ChannelSummary {
        id: "chan-general".into(),
        account_id: AccountId("work".into()),
        title: "General".into(),
        unread_count: 9,
        latest_line: "post".into(),
        team_id: None,
        image: None,
    });
    hub.set_section(HubSection::Channels);

    let rows = hub.channel_list_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].title, "General");
    assert_eq!(rows[0].unread_count, 9);
}

#[test]
fn unread_group_with_fixture_provider_mention_or_reply_appears_on_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "team".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Group,
        title: "Team".into(),
        unread_count: 3,
        latest_line: "standup".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("work".into()), "team");

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Team".to_string()]);
}

#[test]
fn unread_meeting_chat_with_fixture_provider_mention_or_reply_appears_on_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "sprint".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::MeetingChat,
        title: "Sprint".into(),
        unread_count: 1,
        latest_line: "notes".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("work".into()), "sprint");

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Sprint".to_string()]);
}

#[test]
fn unread_channel_with_fixture_provider_mention_or_reply_appears_on_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_channels.push(ChannelSummary {
        id: "chan-general".into(),
        account_id: AccountId("work".into()),
        title: "General".into(),
        unread_count: 9,
        latest_line: "post".into(),
        team_id: None,
        image: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("work".into()), "chan-general");

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["General".to_string()]);
}

#[test]
fn at_word_in_an_unread_group_latest_line_does_not_put_it_on_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "team".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Group,
        title: "Team".into(),
        unread_count: 3,
        latest_line: "@ada standup".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert!(
        titles.is_empty(),
        "@word in the latest line is not a Provider mention flag, got {titles:?}"
    );
}

#[test]
fn at_word_in_an_unread_meeting_chat_latest_line_does_not_put_it_on_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "sprint".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::MeetingChat,
        title: "Sprint".into(),
        unread_count: 1,
        latest_line: "@ada notes".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert!(
        titles.is_empty(),
        "@word in the latest line is not a Provider mention flag, got {titles:?}"
    );
}

#[test]
fn at_word_in_an_unread_channel_latest_line_does_not_put_it_on_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_channels.push(ChannelSummary {
        id: "chan-general".into(),
        account_id: AccountId("work".into()),
        title: "General".into(),
        unread_count: 9,
        latest_line: "@ada post".into(),
        team_id: None,
        image: None,
    });

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert!(
        titles.is_empty(),
        "@word in the latest line is not a Provider mention flag, got {titles:?}"
    );
}

#[test]
fn unread_direct_conversation_appears_on_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "ada".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 2,
        latest_line: "ping".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Ada".to_string()]);
}

struct ActivityChat {
    account_id: AccountId,
    activity: Vec<(String, i64)>,
}

impl ChatProvider for ActivityChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> xbabel_core::SessionHealth {
        xbabel_core::SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
        Ok(Vec::new())
    }

    fn latest_messages(
        &self,
        _conversation_id: &str,
    ) -> Result<Vec<ChatLine>, xbabel_core::ProviderError> {
        Ok(Vec::new())
    }

    fn send_text(
        &mut self,
        _conversation_id: &str,
        _text: &str,
    ) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn latest_message_epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        self.activity
            .iter()
            .find(|(id, _)| id == conversation_id)
            .map(|(_, at)| *at)
    }
}

#[test]
fn reply_needed_list_orders_by_last_activity_newest_first() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(ActivityChat {
        account_id: AccountId("work".into()),
        activity: vec![("ada".into(), 100), ("zeta".into(), 200)],
    }));
    hub.cached_conversations.push(ConversationSummary {
        id: "ada".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 1,
        latest_line: "older".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.cached_conversations.push(ConversationSummary {
        id: "zeta".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Zeta".into(),
        unread_count: 1,
        latest_line: "newer".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Zeta".to_string(), "Ada".to_string()]);
}

#[test]
fn reply_needed_row_without_timestamp_sorts_after_those_with_one_then_by_title() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(ActivityChat {
        account_id: AccountId("work".into()),
        activity: vec![("ada".into(), 100)],
    }));
    for (id, title) in [("zeta", "Zeta"), ("ada", "Ada"), ("mia", "Mia")] {
        hub.cached_conversations.push(ConversationSummary {
            id: id.into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: title.into(),
            unread_count: 1,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
    }

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(
        titles,
        vec!["Ada".to_string(), "Mia".to_string(), "Zeta".to_string()]
    );
}

#[test]
fn reply_needed_list_interleaves_a_channel_by_last_activity() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(ActivityChat {
        account_id: AccountId("work".into()),
        activity: vec![("ada".into(), 100), ("chan-general".into(), 200)],
    }));
    hub.cached_conversations.push(ConversationSummary {
        id: "ada".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 1,
        latest_line: "older".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.cached_channels.push(ChannelSummary {
        id: "chan-general".into(),
        account_id: AccountId("work".into()),
        title: "General".into(),
        unread_count: 9,
        latest_line: "newer".into(),
        team_id: None,
        image: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("work".into()), "chan-general");

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["General".to_string(), "Ada".to_string()]);
}

#[test]
fn sixth_reply_needed_row_stays_on_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    for title in ["A", "B", "C", "D", "E", "F"] {
        hub.cached_conversations.push(ConversationSummary {
            id: title.into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: title.into(),
            unread_count: 1,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
    }

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(
        titles,
        vec![
            "A".to_string(),
            "B".to_string(),
            "C".to_string(),
            "D".to_string(),
            "E".to_string(),
            "F".to_string()
        ]
    );
}

#[test]
fn today_reply_needed_list_does_not_offer_a_jump_to_chats() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    for title in ["A", "B", "C", "D", "E", "F"] {
        hub.cached_conversations.push(ConversationSummary {
            id: title.into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: title.into(),
            unread_count: 1,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
    }

    assert!(!hub.today_unread_column().show_all_chats);
}

fn work_and_personal_config() -> HubConfig {
    HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("work".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("personal".into()),
                display_name: "Personal".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    }
}

fn unread_direct(
    id: &str,
    account: &str,
    context: ContextKind,
    title: &str,
) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId(account.into()),
        context,
        kind: ConversationKind::Direct,
        title: title.into(),
        unread_count: 1,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

#[test]
fn work_context_hides_personal_reply_needed_rows() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(work_and_personal_config(), Box::new(store)).expect("boot");
    hub.cached_conversations
        .push(unread_direct("ada", "work", ContextKind::Work, "Ada"));
    hub.cached_conversations.push(unread_direct(
        "bea",
        "personal",
        ContextKind::Personal,
        "Bea",
    ));
    hub.set_context_filter(ContextFilter::Work);

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Ada".to_string()]);
}

#[test]
fn personal_context_hides_work_reply_needed_rows() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(work_and_personal_config(), Box::new(store)).expect("boot");
    hub.cached_conversations
        .push(unread_direct("ada", "work", ContextKind::Work, "Ada"));
    hub.cached_conversations.push(unread_direct(
        "bea",
        "personal",
        ContextKind::Personal,
        "Bea",
    ));
    hub.set_context_filter(ContextFilter::Personal);

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Bea".to_string()]);
}

#[test]
fn all_context_shows_work_and_personal_reply_needed_rows() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(work_and_personal_config(), Box::new(store)).expect("boot");
    hub.cached_conversations
        .push(unread_direct("ada", "work", ContextKind::Work, "Ada"));
    hub.cached_conversations.push(unread_direct(
        "bea",
        "personal",
        ContextKind::Personal,
        "Bea",
    ));
    hub.set_context_filter(ContextFilter::All);

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Ada".to_string(), "Bea".to_string()]);
}

#[test]
fn reply_needed_direct_row_exposes_the_direct_mark() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations
        .push(unread_direct("ada", "work", ContextKind::Work, "Ada"));

    let row = hub
        .today_unread_column()
        .rows
        .into_iter()
        .next()
        .expect("Ada");
    assert_eq!(row.kind, ConversationKind::Direct);
}

#[test]
fn reply_needed_group_row_exposes_the_group_mark() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "team".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Group,
        title: "Team".into(),
        unread_count: 3,
        latest_line: "standup".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("work".into()), "team");

    let row = hub
        .today_unread_column()
        .rows
        .into_iter()
        .next()
        .expect("Team");
    assert_eq!(row.kind, ConversationKind::Group);
}

#[test]
fn reply_needed_meeting_chat_row_exposes_the_meeting_chat_mark() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "sprint".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::MeetingChat,
        title: "Sprint".into(),
        unread_count: 1,
        latest_line: "notes".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("work".into()), "sprint");

    let row = hub
        .today_unread_column()
        .rows
        .into_iter()
        .next()
        .expect("Sprint");
    assert_eq!(row.kind, ConversationKind::MeetingChat);
}

#[test]
fn reply_needed_channel_row_exposes_the_channel_mark() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_channels.push(ChannelSummary {
        id: "chan-general".into(),
        account_id: AccountId("work".into()),
        title: "General".into(),
        unread_count: 9,
        latest_line: "post".into(),
        team_id: None,
        image: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("work".into()), "chan-general");

    let row = hub
        .today_unread_column()
        .rows
        .into_iter()
        .next()
        .expect("General");
    assert_eq!(row.kind, ConversationKind::Channel);
}

#[test]
fn reply_needed_row_exposes_its_context() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations
        .push(unread_direct("ada", "work", ContextKind::Work, "Ada"));

    let row = hub
        .today_unread_column()
        .rows
        .into_iter()
        .next()
        .expect("Ada");
    assert_eq!(row.context, ContextKind::Work);
}

#[test]
fn reply_needed_channel_row_exposes_its_account_context() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(work_and_personal_config(), Box::new(store)).expect("boot");
    hub.cached_channels.push(ChannelSummary {
        id: "chan-general".into(),
        account_id: AccountId("work".into()),
        title: "General".into(),
        unread_count: 9,
        latest_line: "post".into(),
        team_id: None,
        image: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("work".into()), "chan-general");

    let row = hub
        .today_unread_column()
        .rows
        .into_iter()
        .next()
        .expect("General");
    assert_eq!(row.context, ContextKind::Work);
}

#[test]
fn empty_reply_needed_list_says_nothing_needs_a_reply() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert!(hub.today_unread_column().rows.is_empty());
    assert_eq!(hub.today_nothing_unread(), "Nichts braucht eine Antwort");
}

#[test]
fn today_view_paints_the_reply_needed_list() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let unread = include_str!("../../ui_calendar/today_reply_rows.rs");
    assert!(
        today_view.contains("fn render_today"),
        "shell test names the Today view"
    );
    assert!(today_view.contains("render_today_unread"));
    assert!(unread.contains("today_unread_column()"));
    assert!(unread.contains("today_nothing_unread()"));
}

#[test]
fn today_view_paints_the_reply_needed_kind_mark_and_context() {
    let today_view = include_str!("../../ui_calendar/today_slot.rs");
    let unread = include_str!("../../ui_calendar/today_reply_rows.rs");
    assert!(
        today_view.contains("fn render_today"),
        "shell test names the Today view"
    );
    assert!(
        unread.contains("row.kind"),
        "Today view paints the Direct / Group / MeetingChat / Channel mark"
    );
    assert!(
        unread.contains("today_reply_needed_kind_mark"),
        "Today view paints the localized kind mark"
    );
    assert!(
        unread.contains("row.context"),
        "Today view paints the row Context"
    );
}

#[test]
fn today_view_paints_the_reply_needed_account() {
    let unread = include_str!("../../ui_calendar/today_reply_rows.rs");
    assert!(
        unread.contains("row.account_line()"),
        "Today view paints the row Account"
    );
}

#[test]
fn a_reply_needed_row_names_account_and_direct_email_in_one_line() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    for (id, email) in [("ada", Some("ada@example.com")), ("ben", None)] {
        hub.cached_conversations.push(ConversationSummary {
            id: id.into(),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: id.into(),
            unread_count: 1,
            latest_line: "ping".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: email.map(Into::into),
            direct_participant_id: None,
        });
    }
    let rows = hub.today_unread_column().rows;
    let line = |id: &str| {
        let row = rows.iter().find(|row| row.conversation_id == id);
        let row = row.expect("reply-needed row");
        (row.account_line(), row.account_badge.clone())
    };
    let (ada, account) = line("ada");
    assert_eq!(ada, format!("{account} · ada@example.com"));
    let (ben, account) = line("ben");
    assert_eq!(ben, account);
}

#[test]
fn flagged_channel_unread_counts_toward_today_total_unread() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_channels.push(ChannelSummary {
        id: "chan-general".into(),
        account_id: AccountId("work".into()),
        title: "General".into(),
        unread_count: 9,
        latest_line: "post".into(),
        team_id: None,
        image: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("work".into()), "chan-general");

    assert_eq!(hub.today_unread_column().total_unread, 9);
}

#[test]
fn german_today_reply_needed_kind_marks_follow_interface_language() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.today_reply_needed_kind_mark(ConversationKind::Direct),
        "Direkt"
    );
    assert_eq!(
        hub.today_reply_needed_kind_mark(ConversationKind::Group),
        "Gruppe"
    );
    assert_eq!(
        hub.today_reply_needed_kind_mark(ConversationKind::Bot),
        "Bot"
    );
    assert_eq!(
        hub.today_reply_needed_kind_mark(ConversationKind::Channel),
        "Kanal"
    );
}

#[test]
fn english_today_reply_needed_kind_marks_follow_interface_language() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.today_reply_needed_kind_mark(ConversationKind::Direct),
        "Direct"
    );
    assert_eq!(
        hub.today_reply_needed_kind_mark(ConversationKind::Group),
        "Group"
    );
    assert_eq!(
        hub.today_reply_needed_kind_mark(ConversationKind::Bot),
        "Bot"
    );
    assert_eq!(
        hub.today_reply_needed_kind_mark(ConversationKind::Channel),
        "Channel"
    );
}

#[test]
fn unread_bot_stays_off_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "deploy".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Bot,
        title: "Deploy".into(),
        unread_count: 2,
        latest_line: "built".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert!(
        titles.is_empty(),
        "unread Bot is not Direct and stays off Today, got {titles:?}"
    );
}
