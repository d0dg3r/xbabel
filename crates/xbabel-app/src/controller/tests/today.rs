use super::*;

#[test]
fn fresh_hub_opens_on_today() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert_eq!(hub.section(), HubSection::Today);
}

#[test]
fn today_reports_an_empty_unread_column_when_nothing_is_unread() {
    use xbabel_core::ConversationKind;

    let config = two_teams_config();
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&chat_summary(
            "read",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Gelesen",
            0,
            "fertig",
        ))
        .expect("upsert");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    assert!(hub.today_unread_column().rows.is_empty());
}

#[test]
fn today_unread_column_lists_only_unread_conversations() {
    use xbabel_core::ConversationKind;

    let config = two_teams_config();
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&chat_summary(
            "read",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Gelesen",
            0,
            "fertig",
        ))
        .expect("upsert read");
    store
        .upsert_conversation(&chat_summary(
            "unread",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ungelesen",
            3,
            "ping",
        ))
        .expect("upsert unread");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let column = hub.today_unread_column();
    let titles: Vec<_> = column.rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, vec!["Ungelesen"]);
}

#[test]
fn today_unread_column_orders_conversations_by_title() {
    use xbabel_core::{ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![
            chat_summary(
                "zeta",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Zeta",
                1,
                "spaeter",
            ),
            chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                2,
                "zuerst",
            ),
        ]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    let column = hub.today_unread_column();
    let titles: Vec<_> = column.rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, vec!["Ada", "Zeta"]);
}

#[test]
fn today_unread_column_follows_the_active_context() {
    use xbabel_core::ConversationKind;

    let config = two_teams_config();
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            2,
            "arbeit",
        ))
        .expect("upsert ada");
    store
        .upsert_conversation(&chat_summary(
            "family",
            "teams:personal:2",
            ContextKind::Personal,
            ConversationKind::Group,
            "Familie",
            4,
            "privat",
        ))
        .expect("upsert family");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_context_filter(ContextFilter::Work);
    let column = hub.today_unread_column();
    let titles: Vec<_> = column.rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, vec!["Ada"]);
}

#[test]
fn today_unread_column_lists_every_reply_needed_row_without_a_cap() {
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
    let column = hub.today_unread_column();
    let titles: Vec<_> = column.rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, vec!["A", "B", "C", "D", "E", "F"]);
}

#[test]
fn today_unread_column_lists_unread_directs_and_bots_and_skips_unflagged_groups_and_channels() {
    use xbabel_core::{ChannelSummary, ConversationKind, SessionHealth};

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
                1,
                "hi",
            ),
            chat_summary(
                "bot",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Bot,
                "Deploy",
                2,
                "built",
            ),
            chat_summary(
                "team",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Group,
                "Team",
                3,
                "standup",
            ),
            chat_summary(
                "meet",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::MeetingChat,
                "Sprint",
                1,
                "notes",
            ),
            chat_summary(
                "read",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Gelesen",
                0,
                "fertig",
            ),
        ]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    hub.cached_channels.push(ChannelSummary {
        id: "chan-general".into(),
        account_id: AccountId("teams:org:1".into()),
        title: "General".into(),
        unread_count: 9,
        latest_line: "post".into(),
        team_id: None,
        image: None,
    });

    let column = hub.today_unread_column();
    let titles: Vec<_> = column.rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, vec!["Ada", "Deploy"]);
}

#[test]
fn today_omits_a_channel_from_the_unread_list() {
    use xbabel_core::ConversationKind;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(chat_summary(
        "ada",
        "teams:org:1",
        ContextKind::Work,
        ConversationKind::Direct,
        "Ada",
        1,
        "hi",
    ));
    hub.cached_conversations.push(chat_summary(
        "general",
        "teams:org:1",
        ContextKind::Work,
        ConversationKind::Channel,
        "General",
        4,
        "stand-up",
    ));

    let column = hub.today_unread_column();
    let titles: Vec<_> = column.rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, vec!["Ada"]);
}

#[test]
fn today_unread_row_exposes_title_account_badge_count_and_latest_line() {
    use xbabel_core::ConversationKind;

    let config = two_teams_config();
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            4,
            "Ship it",
        ))
        .expect("upsert");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let column = hub.today_unread_column();
    let row = &column.rows[0];
    assert_eq!(
        (
            row.title.as_str(),
            row.account_badge.as_str(),
            row.unread_count,
            row.latest_line.as_str(),
        ),
        ("Ada", "Work", 4, "Ship it")
    );
}

#[test]
fn today_unread_shows_direct_participant_email_from_the_provider() {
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

    let row = hub
        .today_unread_column()
        .rows
        .into_iter()
        .next()
        .expect("unread row");
    assert_eq!(
        row.direct_participant_email.as_deref(),
        Some("ada@example.com")
    );
}

#[test]
fn today_unread_group_omits_the_address_line() {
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
        3,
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
    hub.fixture_today_provider_mention_or_reply(&AccountId("teams:org:1".into()), "team");

    let row = hub
        .today_unread_column()
        .rows
        .into_iter()
        .next()
        .expect("unread row");
    assert_eq!(row.direct_participant_email, None);
}

#[test]
fn today_unread_direct_without_email_omits_the_address_line() {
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

    let row = hub
        .today_unread_column()
        .rows
        .into_iter()
        .next()
        .expect("unread row");
    assert_eq!(row.direct_participant_email, None);
}

#[test]
fn today_unread_account_badge_stays_the_own_account_name() {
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

    let row = hub
        .today_unread_column()
        .rows
        .into_iter()
        .next()
        .expect("unread row");
    assert_eq!(row.account_badge, "Work");
}

#[test]
fn opening_a_today_group_row_activates_groups_on_that_conversation() {
    use xbabel_core::{ChatLine, ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "team",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Group,
            "Team",
            3,
            "standup",
        )]),
        messages: Ok(vec![ChatLine {
            links: Vec::new(),
            id: "m1".into(),
            body: "latest page".into(),
            parts: Vec::new(),
            edited: false,
            edit_locked: false,
            own_text: None,
            delete_locked: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
            sent_epoch_secs: None,
        }]),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    hub.fixture_today_provider_mention_or_reply(&AccountId("teams:org:1".into()), "team");
    let column = hub.today_unread_column();
    let team = column
        .rows
        .iter()
        .find(|row| row.title == "Team")
        .expect("team row");

    hub.open_today_unread(&team.account_id, &team.conversation_id)
        .expect("open team");

    assert_eq!(hub.section(), HubSection::Groups);
    assert_eq!(hub.selected_conversation_id(), Some("team"));
}

#[test]
fn opening_a_today_meeting_chat_row_activates_groups_on_that_conversation() {
    use xbabel_core::{ChatLine, ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "sprint",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::MeetingChat,
            "Sprint",
            1,
            "notes",
        )]),
        messages: Ok(vec![ChatLine {
            links: Vec::new(),
            id: "m1".into(),
            body: "latest page".into(),
            parts: Vec::new(),
            edited: false,
            edit_locked: false,
            own_text: None,
            delete_locked: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
            sent_epoch_secs: None,
        }]),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    hub.fixture_today_provider_mention_or_reply(&AccountId("teams:org:1".into()), "sprint");
    let column = hub.today_unread_column();
    let sprint = column
        .rows
        .iter()
        .find(|row| row.title == "Sprint")
        .expect("sprint row");

    hub.open_today_unread(&sprint.account_id, &sprint.conversation_id)
        .expect("open sprint");

    assert_eq!(hub.section(), HubSection::Groups);
    assert_eq!(hub.selected_conversation_id(), Some("sprint"));
}

#[test]
fn opening_a_today_bot_row_activates_chats_on_that_conversation() {
    use xbabel_core::{ChatLine, ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "deploy",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Bot,
            "Deploy",
            2,
            "built",
        )]),
        messages: Ok(vec![ChatLine {
            links: Vec::new(),
            id: "m1".into(),
            body: "latest page".into(),
            parts: Vec::new(),
            edited: false,
            edit_locked: false,
            own_text: None,
            delete_locked: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
            sent_epoch_secs: None,
        }]),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    let column = hub.today_unread_column();
    let deploy = column
        .rows
        .iter()
        .find(|row| row.title == "Deploy")
        .expect("deploy row");

    hub.open_today_unread(&deploy.account_id, &deploy.conversation_id)
        .expect("open deploy");

    assert_eq!(hub.section(), HubSection::Chats);
    assert_eq!(hub.selected_conversation_id(), Some("deploy"));
}
