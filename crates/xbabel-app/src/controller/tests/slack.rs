use super::*;

#[test]
fn set_slack_account_enabled_toggles_without_wiping_token() {
    use xbabel_slack::slack_secret_key;
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let slack_id = hub
        .add_slack_account(
            "Homelab Slack",
            "T01234567",
            "example-team",
            "U0ABCDEF",
            "xoxp-keep_me",
            ContextKind::Work,
        )
        .expect("add");
    hub.set_slack_account_enabled(&slack_id, false)
        .expect("disable");
    assert!(!hub.config().slack_accounts[0].enabled);
    let account_id = hub.config().slack_accounts[0].account_id.clone();
    let key = slack_secret_key(&account_id, &slack_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("xoxp-keep_me")
    );
    hub.set_slack_account_enabled(&slack_id, true)
        .expect("enable");
    assert!(hub.config().slack_accounts[0].enabled);
}

#[test]
fn add_slack_account_stores_token_in_secret_store_and_attaches_live_provider() {
    use xbabel_core::ProviderKind;
    use xbabel_slack::slack_secret_key;
    use xbabel_store::{InMemorySecretStore, load_config};

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");

    let account_key = hub
        .add_slack_account(
            "Homelab Slack",
            "T01234567",
            "example-team",
            "U0ABCDEF",
            "xoxp-slack-user-token-secret",
            ContextKind::Work,
        )
        .expect("add slack");

    let saved = std::fs::read_to_string(&cfg_path).expect("read config");
    assert!(!saved.contains("xoxp-slack-user-token-secret"));
    let reloaded = load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.slack_accounts.len(), 1);
    assert_eq!(reloaded.slack_accounts[0].id, account_key);
    assert_eq!(reloaded.slack_accounts[0].team_id, "T01234567");
    assert_eq!(reloaded.slack_accounts[0].team_name, "example-team");
    assert_eq!(reloaded.slack_accounts[0].user_id, "U0ABCDEF");
    assert!(reloaded.slack_accounts[0].enabled);
    assert!(
        reloaded
            .accounts
            .iter()
            .any(|a| a.provider == ProviderKind::Slack)
    );

    let account_id = reloaded.slack_accounts[0].account_id.clone();
    let key = slack_secret_key(&account_id, &account_key);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("xoxp-slack-user-token-secret")
    );
    assert!(
        hub.has_chat_provider(&account_id),
        "live SlackHttpChatProvider must attach on add"
    );
}

#[test]
fn talk_and_slack_conversations_merge_under_context_filter() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_slack::FakeSlackChatProvider;
    use xbabel_talk::FakeTalkChatProvider;

    let store = SqliteHubStore::open_in_memory().expect("store");
    use xbabel_store::InMemorySecretStore;
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");

    let talk_id = hub
        .add_talk_account(
            "Talk Personal",
            "https://cloud.example.lan",
            "joe",
            "talk-app-pw",
            ContextKind::Personal,
        )
        .expect("talk");
    let talk_account = hub
        .config()
        .talk_accounts
        .iter()
        .find(|a| a.id == talk_id)
        .unwrap()
        .account_id
        .clone();

    let slack_id = hub
        .add_slack_account(
            "Slack Work",
            "T01234567",
            "example-team",
            "U0ABCDEF",
            "xoxp-token",
            ContextKind::Work,
        )
        .expect("slack");
    let slack_account = hub
        .config()
        .slack_accounts
        .iter()
        .find(|a| a.id == slack_id)
        .unwrap()
        .account_id
        .clone();

    let mut talk = FakeTalkChatProvider::new(talk_account.clone());
    talk.conversations = vec![ConversationSummary {
        id: "personal-dm".into(),
        account_id: talk_account.clone(),
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Talk Home".into(),
        unread_count: 1,
        latest_line: "familie".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    hub.attach_chat_provider(Box::new(talk));

    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![ConversationSummary {
        id: "D001".into(),
        account_id: slack_account,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Slack Office".into(),
        unread_count: 3,
        latest_line: "standup".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    hub.attach_chat_provider(Box::new(slack));

    hub.refresh_live_inbox();
    let all: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(all, vec!["Slack Office", "Talk Home"]);

    hub.set_context_filter(ContextFilter::Work);
    let work: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(work, vec!["Slack Office"]);

    hub.set_context_filter(ContextFilter::Personal);
    let personal: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(personal, vec!["Talk Home"]);
}

#[test]
fn slack_refresh_skips_disabled_accounts() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let slack_id = hub.config().slack_accounts[0].id.clone();
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![ConversationSummary {
        id: "D001".into(),
        account_id: slack_account,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Slack Ada".into(),
        unread_count: 2,
        latest_line: "ping".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    hub.attach_chat_provider(Box::new(slack));
    hub.set_slack_account_enabled(&slack_id, false)
        .expect("disable");
    hub.refresh_live_inbox();
    assert!(hub.visible_conversations().is_empty());
}

#[test]
fn slack_refresh_upserts_conversations_into_visible_inbox() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    // Public channels are filtered in xbabel-slack (`map_slack_conversation_kind`);
    // private Slack channels map to Group so Hub `is_stored` keeps them.
    slack.conversations = vec![
        ConversationSummary {
            id: "D001".into(),
            account_id: slack_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Slack Ada".into(),
            unread_count: 2,
            latest_line: "ping".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
        ConversationSummary {
            id: "G001".into(),
            account_id: slack_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "#secret-ops".into(),
            unread_count: 1,
            latest_line: "private".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
    ];
    hub.attach_chat_provider(Box::new(slack));
    hub.refresh_live_inbox();

    let titles: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(titles, vec!["#secret-ops", "Slack Ada"]);
}

#[test]
fn slack_context_filter_hides_chats_outside_selected_context() {
    use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![ConversationSummary {
        id: "D001".into(),
        account_id: slack_account.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Slack Ada".into(),
        unread_count: 1,
        latest_line: "hey".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    hub.attach_chat_provider(Box::new(slack));

    let teams = AccountId("teams:personal:2".into());
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: teams,
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "home",
            "teams:personal:2",
            ContextKind::Personal,
            ConversationKind::Direct,
            "Home",
            0,
            "yo",
        )]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));

    hub.refresh_live_inbox();
    let all: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(all, vec!["Home", "Slack Ada"]);

    hub.set_context_filter(ContextFilter::Work);
    let work: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(work, vec!["Slack Ada"]);

    hub.set_context_filter(ContextFilter::Personal);
    let personal: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(personal, vec!["Home"]);
}

#[test]
fn slack_list_error_leaves_cached_conversations_intact() {
    use xbabel_core::{ConversationKind, ConversationSummary, ProviderError};
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![ConversationSummary {
        id: "D001".into(),
        account_id: slack_account.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Keep Me".into(),
        unread_count: 1,
        latest_line: "ok".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    hub.attach_chat_provider(Box::new(slack));
    hub.refresh_live_inbox();
    assert_eq!(hub.visible_conversations()[0].title, "Keep Me");

    let mut failing = FakeSlackChatProvider::new(slack_account);
    failing.list_error = Some(ProviderError::new("slack list down"));
    hub.attach_chat_provider(Box::new(failing));
    hub.refresh_live_inbox();
    assert_eq!(hub.chat_error(), Some("slack list down"));
    assert_eq!(hub.visible_conversations()[0].title, "Keep Me");
}

#[test]
fn slack_open_conversation_loads_latest_page() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![ConversationSummary {
        id: "D001".into(),
        account_id: slack_account,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Slack Ada".into(),
        unread_count: 2,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    slack.messages.insert(
        "D001".into(),
        vec![ChatLine {
            id: "1710000000.000100".into(),
            body: "hello from slack".into(),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
        }],
    );
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(slack)));
    hub.refresh_live_inbox();

    hub.open_conversation("D001").expect("open");
    hub.settle_open_history();
    assert_eq!(hub.open_thread().unwrap().lines[0].body, "hello from slack");
}

#[test]
fn slack_open_conversation_marks_read_when_session_up() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![ConversationSummary {
        id: "D001".into(),
        account_id: slack_account,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Slack Ada".into(),
        unread_count: 2,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    slack.messages.insert(
        "D001".into(),
        vec![ChatLine {
            id: "1710000000.000100".into(),
            body: "hello from slack".into(),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
        }],
    );
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(slack)));
    hub.refresh_live_inbox();
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .find(|c| c.id == "D001")
            .unwrap()
            .unread_count,
        2
    );

    hub.open_conversation("D001").expect("open");
    hub.settle_open_history();
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .find(|c| c.id == "D001")
            .unwrap()
            .unread_count,
        0
    );
}

#[test]
fn slack_send_text_appends_to_open_conversation() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![ConversationSummary {
        id: "D001".into(),
        account_id: slack_account,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Slack Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    slack.messages.insert(
        "D001".into(),
        vec![ChatLine {
            id: "1710000000.000100".into(),
            body: "hi".into(),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
        }],
    );
    hub.attach_chat_provider(Box::new(slack));
    hub.refresh_live_inbox();
    hub.open_conversation("D001").expect("open");
    hub.send_conversation_text("D001", "pong").expect("send");
    assert_eq!(
        hub.open_thread().unwrap().lines.last().unwrap().body,
        "pong"
    );
}

#[test]
fn slack_send_failure_shows_not_sent_and_keeps_list() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary, ProviderError};
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![ConversationSummary {
        id: "D001".into(),
        account_id: slack_account.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Slack Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    slack.messages.insert(
        "D001".into(),
        vec![ChatLine {
            id: "1710000000.000100".into(),
            body: "hi".into(),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
        }],
    );
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(slack)));
    hub.refresh_live_inbox();
    hub.open_conversation("D001").expect("open");
    assert_eq!(hub.visible_conversations().len(), 1);

    let mut failing = FakeSlackChatProvider::new(slack_account);
    failing.conversations = vec![ConversationSummary {
        id: "D001".into(),
        account_id: hub.config().slack_accounts[0].account_id.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Slack Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    failing.send_error = Some(ProviderError::new("slack send down"));
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(failing)));
    hub.send_conversation_text("D001", "again")
        .expect("send starts");
    hub.poll_chat_actions();
    let refused = hub.open_thread().unwrap().lines.last().unwrap().id.clone();
    assert!(hub.pending_message_offers_retry(&refused));
    assert_eq!(hub.visible_conversations().len(), 1);
}
