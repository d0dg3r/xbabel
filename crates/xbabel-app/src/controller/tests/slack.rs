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
            root_id: None,
            links: Vec::new(),
            id: "1710000000.000100".into(),
            body: "hello from slack".into(),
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
        }],
    );
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(slack)));
    hub.refresh_live_inbox();

    hub.open_conversation("D001").expect("open");
    hub.refresh_stream(12);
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
            root_id: None,
            links: Vec::new(),
            id: "1710000000.000100".into(),
            body: "hello from slack".into(),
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
    hub.refresh_stream(12);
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
fn slack_refresh_stream_returns_before_auth_test_finishes() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::{Duration, Instant};

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let api_base = format!("http://{}", listener.local_addr().expect("addr"));
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 8192];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            if request.contains("/auth.test") {
                thread::sleep(Duration::from_millis(1500));
            }
            let payload = if request.contains("/auth.test") {
                r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#
            } else if request.contains("/users.conversations") {
                r#"{"ok":true,"channels":[],"response_metadata":{"next_cursor":""}}"#
            } else if request.contains("/users.list") {
                r#"{"ok":true,"members":[],"response_metadata":{"next_cursor":""}}"#
            } else {
                r#"{"ok":false,"error":"unknown_method"}"#
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    hub.set_slack_api_base(&api_base);
    hub.attach_blocking_chat_provider(Box::new(xbabel_slack::SlackHttpChatProvider::with_context(
        slack_account,
        "xoxp-token".into(),
        api_base,
        ContextKind::Work,
    )));

    let started = Instant::now();
    let _ = hub.refresh_stream(12);
    assert!(
        started.elapsed() < Duration::from_millis(800),
        "the Slack list tick must not wait on auth.test"
    );
}

#[test]
fn sending_slack_text_returns_before_post_message_finishes() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::{Duration, Instant};

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let api_base = format!("http://{}", listener.local_addr().expect("addr"));
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 16384];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            if request.contains("/chat.postMessage") {
                thread::sleep(Duration::from_millis(1500));
            }
            let payload = if request.contains("/auth.test") {
                r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#
            } else if request.contains("/users.conversations") {
                r#"{"ok":true,"channels":[{"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","updated":1700000001000}],"response_metadata":{"next_cursor":""}}"#
            } else if request.contains("/users.list") {
                r#"{"ok":true,"members":[{"id":"UADA","profile":{"display_name":"Ada"}}],"response_metadata":{"next_cursor":""}}"#
            } else if request.contains("/conversations.info") {
                r#"{"ok":true,"channel":{"id":"D1","unread_count_display":0,"latest":{"ts":"1700000002.000100","text":"hi","user":"UADA"}}}"#
            } else if request.contains("/conversations.history") {
                r#"{"ok":true,"messages":[{"ts":"1700000002.000100","user":"UADA","text":"hi"}]}"#
            } else if request.contains("/conversations.mark")
                || request.contains("/chat.postMessage")
            {
                r#"{"ok":true}"#
            } else {
                r#"{"ok":false,"error":"unknown_method"}"#
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    hub.set_slack_api_base(&api_base);
    hub.attach_blocking_chat_provider(Box::new(xbabel_slack::SlackHttpChatProvider::with_context(
        slack_account,
        "xoxp-token".into(),
        api_base,
        ContextKind::Work,
    )));
    hub.refresh_live_inbox();
    hub.open_conversation("D1").expect("open");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        hub.refresh_stream(12);
        if hub
            .open_thread()
            .is_some_and(|thread| !thread.lines.is_empty())
        {
            break;
        }
        if Instant::now() > deadline {
            panic!("Slack open did not apply");
        }
        thread::sleep(Duration::from_millis(10));
    }

    let started = Instant::now();
    hub.send_conversation_text("D1", "pong")
        .expect("send begin");
    assert!(
        started.elapsed() < Duration::from_millis(800),
        "sending Slack text must not wait on chat.postMessage"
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
            root_id: None,
            links: Vec::new(),
            id: "1710000000.000100".into(),
            body: "hi".into(),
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
        }],
    );
    hub.attach_chat_provider(Box::new(slack));
    hub.refresh_live_inbox();
    hub.open_conversation("D001").expect("open");
    hub.refresh_stream(12);
    hub.send_conversation_text("D001", "pong").expect("send");
    hub.refresh_stream(12);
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
            root_id: None,
            links: Vec::new(),
            id: "1710000000.000100".into(),
            body: "hi".into(),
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
        }],
    );
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(slack)));
    hub.refresh_live_inbox();
    hub.open_conversation("D001").expect("open");
    hub.refresh_stream(12);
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

fn serve_slack_auth_test(body: &str) -> String {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::Duration;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let payload = body.to_string();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    thread::sleep(Duration::from_millis(20));
    format!("http://127.0.0.1:{port}")
}

#[test]
fn paste_slack_user_token_stores_identity_from_auth_test() {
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
    let api_base = serve_slack_auth_test(
        r#"{"ok":true,"url":"https://example.slack.com/","team":"Example Team","user":"joe","team_id":"T0AUTHTEST","user_id":"U0AUTHUSER"}"#,
    );
    hub.set_slack_api_base(&api_base);

    hub.begin_slack_user_token_paste(
        "Homelab Slack",
        "xoxp-paste-user-token-secret",
        ContextKind::Work,
    )
    .expect("begin paste");
    let slack_id = {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            if let Some(result) = hub.take_slack_user_token_paste() {
                break result.expect("paste");
            }
            if std::time::Instant::now() > deadline {
                panic!("paste identity did not finish");
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };

    let saved = std::fs::read_to_string(&cfg_path).expect("read config");
    assert!(!saved.contains("xoxp-paste-user-token-secret"));
    let reloaded = load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.slack_accounts.len(), 1);
    assert_eq!(reloaded.slack_accounts[0].id, slack_id);
    assert_eq!(reloaded.slack_accounts[0].team_id, "T0AUTHTEST");
    assert_eq!(reloaded.slack_accounts[0].team_name, "Example Team");
    assert_eq!(reloaded.slack_accounts[0].user_id, "U0AUTHUSER");
    let account_id = reloaded.slack_accounts[0].account_id.clone();
    let key = slack_secret_key(&account_id, &slack_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("xoxp-paste-user-token-secret")
    );
    assert!(
        hub.has_chat_provider(&account_id),
        "live Slack Provider must attach after paste"
    );
}

#[test]
fn successful_slack_paste_starts_background_list_refresh() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use xbabel_store::InMemorySecretStore;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let list_requests = Arc::new(Mutex::new(0u32));
    let list_slot = Arc::clone(&list_requests);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 8192];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            let payload = if request.contains("/auth.test") {
                r#"{"ok":true,"team":"Example Team","team_id":"T0AUTHTEST","user_id":"U0AUTHUSER"}"#
                    .to_string()
            } else if request.contains("/users.conversations")
                || request.contains("/conversations.list")
            {
                *list_slot.lock().expect("list") += 1;
                r#"{"ok":true,"channels":[]}"#.to_string()
            } else if request.contains("/users.list") {
                r#"{"ok":true,"members":[]}"#.to_string()
            } else {
                r#"{"ok":false,"error":"unknown_method"}"#.to_string()
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_slack_api_base(&format!("http://127.0.0.1:{port}"));
    hub.begin_slack_user_token_paste(
        "Homelab Slack",
        "xoxp-paste-user-token-secret",
        ContextKind::Work,
    )
    .expect("begin paste");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if let Some(result) = hub.take_slack_user_token_paste() {
            result.expect("paste");
            break;
        }
        if std::time::Instant::now() > deadline {
            panic!("paste identity did not finish");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while *list_requests.lock().expect("list") == 0 && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        *list_requests.lock().expect("list") > 0,
        "successful paste must start background Slack list refresh"
    );
}

#[test]
fn slack_paste_missing_scope_shows_the_catalog_sentence() {
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let api_base = serve_slack_auth_test(r#"{"ok":false,"error":"missing_scope"}"#);
    hub.set_slack_api_base(&api_base);
    hub.begin_slack_user_token_paste(
        "Homelab Slack",
        "xoxp-paste-user-token-secret",
        ContextKind::Work,
    )
    .expect("begin paste");
    let err = {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            if let Some(result) = hub.take_slack_user_token_paste() {
                break result.expect_err("missing_scope must refuse paste");
            }
            if std::time::Instant::now() > deadline {
                panic!("paste identity did not finish");
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };
    let shown = hub.visible_failure(&err.message);
    assert_eq!(
        shown,
        "Fehler: Slack fehlen Berechtigungen. Ergänze die Benutzerrechte und melde dich neu an."
    );
    assert!(!shown.contains("missing_scope"));
    assert!(!shown.contains("auth.test failed"));
    assert!(hub.config().slack_accounts.is_empty());
}

#[test]
fn paste_slack_app_level_token_does_not_create_account() {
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
    let api_base = serve_slack_auth_test(
        r#"{"ok":true,"team":"Example Team","team_id":"T0AUTHTEST","user_id":"U0AUTHUSER"}"#,
    );
    hub.set_slack_api_base(&api_base);

    let err = hub
        .begin_slack_user_token_paste("Homelab Slack", "xapp-level-token", ContextKind::Work)
        .expect_err("app-level token must be refused");
    assert_eq!(err.message, "Slack braucht ein klassisches Benutzer-Token.");
    assert_ne!(err.message, hub.settings_slack_credentials_required());
    assert!(hub.config().slack_accounts.is_empty());
    let key = slack_secret_key(&AccountId("slack-1".into()), "src-slack-1");
    assert_eq!(hub.secrets().get_secret(&key).expect("get"), None);
}

#[test]
fn paste_slack_bot_token_does_not_create_account() {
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
    let api_base = serve_slack_auth_test(
        r#"{"ok":true,"team":"Example Team","team_id":"T0AUTHTEST","user_id":"U0AUTHUSER"}"#,
    );
    hub.set_slack_api_base(&api_base);

    let err = hub
        .begin_slack_user_token_paste("Homelab Slack", "xoxb-bot-token", ContextKind::Work)
        .expect_err("bot token must be refused");
    assert_eq!(err.message, "Slack braucht ein klassisches Benutzer-Token.");
    assert!(hub.config().slack_accounts.is_empty());
    let key = slack_secret_key(&AccountId("slack-1".into()), "src-slack-1");
    assert_eq!(hub.secrets().get_secret(&key).expect("get"), None);
}

#[test]
fn paste_slack_rotated_token_does_not_create_account() {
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
    let api_base = serve_slack_auth_test(
        r#"{"ok":true,"team":"Example Team","team_id":"T0AUTHTEST","user_id":"U0AUTHUSER"}"#,
    );
    hub.set_slack_api_base(&api_base);

    let err = hub
        .begin_slack_user_token_paste(
            "Homelab Slack",
            "xoxe.xoxp-rotated-token",
            ContextKind::Work,
        )
        .expect_err("rotated token must be refused");
    assert_eq!(err.message, "Slack braucht ein klassisches Benutzer-Token.");
    assert!(hub.config().slack_accounts.is_empty());
    let key = slack_secret_key(&AccountId("slack-1".into()), "src-slack-1");
    assert_eq!(hub.secrets().get_secret(&key).expect("get"), None);
}

#[test]
fn slack_browser_sign_in_starts_loopback_pkce_when_client_credentials_are_available() {
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_slack_oauth_client_credentials("client-abc", "client-secret");

    let pkce = hub
        .begin_slack_browser_sign_in("http://127.0.0.1:9/callback")
        .expect("credentials available");
    let url = pkce.authorize_url();
    assert!(url.contains("code_challenge="));
    assert!(url.contains("code_challenge_method=S256"));
    assert!(url.contains("client_id=client-abc"));
}

#[test]
fn slack_settings_paste_without_oauth_uses_token_path() {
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

    let api_base = serve_slack_auth_test(
        r#"{"ok":true,"team":"Example Team","team_id":"T0AUTHTEST","user_id":"U0AUTHUSER"}"#,
    );
    hub.set_slack_api_base(&api_base);
    hub.begin_slack_user_token_paste("", "xoxp-paste-without-oauth", ContextKind::Personal)
        .expect("begin paste");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if let Some(result) = hub.take_slack_user_token_paste() {
            result.expect("paste");
            break;
        }
        if std::time::Instant::now() > deadline {
            panic!("paste identity did not finish");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }

    let reloaded = load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.slack_accounts.len(), 1);
    assert_eq!(reloaded.slack_accounts[0].team_id, "T0AUTHTEST");
    assert_eq!(reloaded.slack_accounts[0].user_id, "U0AUTHUSER");
}
