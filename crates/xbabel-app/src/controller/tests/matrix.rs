use super::*;

#[test]
fn set_matrix_account_enabled_toggles_without_wiping_token() {
    use xbabel_matrix::matrix_secret_key;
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
    let matrix_id = hub
        .add_matrix_account(
            "Matrix",
            "https://matrix.example.test",
            "@joe:example.test",
            "DEV1",
            "syt_keep_me",
            ContextKind::Work,
        )
        .expect("add");
    hub.set_matrix_account_enabled(&matrix_id, false)
        .expect("disable");
    assert!(!hub.config().matrix_accounts[0].enabled);
    let account_id = hub.config().matrix_accounts[0].account_id.clone();
    let key = matrix_secret_key(&account_id, &matrix_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("syt_keep_me")
    );
    hub.set_matrix_account_enabled(&matrix_id, true)
        .expect("enable");
    assert!(hub.config().matrix_accounts[0].enabled);
}

#[test]
fn matrix_send_text_reaches_provider_and_failed_send_keeps_list() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary, ProviderError};
    use xbabel_matrix::FakeMatrixChatProvider;

    let (mut hub, matrix_account) = boot_matrix_hub();
    let mut matrix = FakeMatrixChatProvider::new(matrix_account.clone());
    matrix.conversations = vec![ConversationSummary {
        id: "!dm:example.test".into(),
        account_id: matrix_account,
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    matrix.messages.insert(
        "!dm:example.test".into(),
        vec![ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "m1".into(),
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
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(matrix)));
    hub.refresh_live_inbox();
    hub.open_conversation("!dm:example.test").expect("open");
    hub.settle_open_history();
    hub.send_conversation_text("!dm:example.test", "pong")
        .expect("send");
    hub.poll_chat_actions();
    assert_eq!(
        hub.open_thread().unwrap().lines.last().unwrap().body,
        "pong"
    );

    // Re-attach provider that fails send; list must remain.
    let mut failing =
        FakeMatrixChatProvider::new(hub.config().matrix_accounts[0].account_id.clone());
    failing.conversations = vec![ConversationSummary {
        id: "!dm:example.test".into(),
        account_id: hub.config().matrix_accounts[0].account_id.clone(),
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    failing.send_error = Some(ProviderError::new("homeserver down"));
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(failing)));
    hub.send_conversation_text("!dm:example.test", "again")
        .expect("send starts");
    hub.poll_chat_actions();
    let refused = hub.open_thread().unwrap().lines.last().unwrap().id.clone();
    assert!(hub.pending_message_offers_retry(&refused));
    assert_eq!(hub.visible_conversations().len(), 1);
}

#[test]
fn matrix_open_conversation_loads_latest_page_and_marks_read() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
    use xbabel_matrix::FakeMatrixChatProvider;

    let (mut hub, matrix_account) = boot_matrix_hub();
    let mut matrix = FakeMatrixChatProvider::new(matrix_account.clone());
    matrix.conversations = vec![ConversationSummary {
        id: "!plain:example.test".into(),
        account_id: matrix_account,
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Plain".into(),
        unread_count: 2,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    matrix.messages.insert(
        "!plain:example.test".into(),
        vec![ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "m1".into(),
            body: "hello from matrix".into(),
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
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(matrix)));
    hub.refresh_live_inbox();

    hub.open_conversation("!plain:example.test").expect("open");
    hub.settle_open_history();
    assert_eq!(
        hub.open_thread().unwrap().lines[0].body,
        "hello from matrix"
    );
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .find(|c| c.id == "!plain:example.test")
            .unwrap()
            .unread_count,
        0
    );
}

#[test]
fn matrix_offline_session_keeps_list_and_blocks_history() {
    use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
    use xbabel_matrix::FakeMatrixChatProvider;

    let (mut hub, matrix_account) = boot_matrix_hub();
    let mut matrix = FakeMatrixChatProvider::new(matrix_account.clone());
    matrix.health = SessionHealth::Offline;
    matrix.conversations = vec![ConversationSummary {
        id: "!plain:example.test".into(),
        account_id: matrix_account.clone(),
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Plain".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    hub.attach_chat_provider(Box::new(matrix));
    // Seed cache while "connected" path already ran via add; push row manually via refresh with Connected first.
    let mut connected = FakeMatrixChatProvider::new(matrix_account.clone());
    connected.conversations = vec![ConversationSummary {
        id: "!plain:example.test".into(),
        account_id: matrix_account.clone(),
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Plain".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    hub.attach_chat_provider(Box::new(connected));
    hub.refresh_live_inbox();
    hub.call
        .session_use
        .insert(matrix_account, SessionUse::Down);
    assert!(hub.open_conversation("!plain:example.test").is_err());
    assert_eq!(hub.visible_conversations().len(), 1);
}

#[test]
fn matrix_undecryptable_room_surfaces_element_fallback_without_dropping_list() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_matrix::{FakeMatrixChatProvider, MATRIX_ELEMENT_FALLBACK};

    let (mut hub, matrix_account) = boot_matrix_hub();
    let mut matrix = FakeMatrixChatProvider::new(matrix_account.clone());
    matrix.conversations = vec![ConversationSummary {
        id: "!e2ee:example.test".into(),
        account_id: matrix_account,
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Secret".into(),
        unread_count: 1,
        latest_line: "??".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    matrix.undecryptable.insert("!e2ee:example.test".into());
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(matrix)));
    hub.refresh_live_inbox();

    hub.open_conversation("!e2ee:example.test").expect("open");
    hub.settle_open_history();
    let mark = hub.open_history_mark_text().expect("could-not-load mark");
    assert!(mark.contains(MATRIX_ELEMENT_FALLBACK), "{mark}");
    assert!(
        hub.visible_conversations()
            .iter()
            .any(|c| c.id == "!e2ee:example.test")
    );
}

#[test]
fn matrix_and_teams_conversations_merge_under_context_filter() {
    use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
    use xbabel_matrix::FakeMatrixChatProvider;
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");

    let matrix_id = hub
        .add_matrix_account(
            "Matrix",
            "https://matrix.example.test",
            "@joe:example.test",
            "DEV1",
            "token",
            ContextKind::Personal,
        )
        .expect("matrix");
    let matrix_account = hub
        .config()
        .matrix_accounts
        .iter()
        .find(|a| a.id == matrix_id)
        .unwrap()
        .account_id
        .clone();

    let mut matrix = FakeMatrixChatProvider::new(matrix_account.clone());
    matrix.conversations = vec![
        ConversationSummary {
            id: "!dm:example.test".into(),
            account_id: matrix_account.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Matrix Ada".into(),
            unread_count: 1,
            latest_line: "hey".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
        ConversationSummary {
            id: "!lobby:example.test".into(),
            account_id: matrix_account.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Channel,
            title: "#general".into(),
            unread_count: 9,
            latest_line: "noise".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
    ];
    hub.attach_chat_provider(Box::new(matrix));

    let teams = AccountId("teams:org:1".into());
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: teams.clone(),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "teams-ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Teams Ada",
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
    assert_eq!(all, vec!["Matrix Ada", "Teams Ada"]);

    hub.set_context_filter(ContextFilter::Personal);
    let personal: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(personal, vec!["Matrix Ada"]);
    assert!(!personal.contains(&"#general"));
}

#[test]
fn add_matrix_account_stores_token_in_secret_store_and_attaches_chat_provider() {
    use xbabel_core::ProviderKind;
    use xbabel_matrix::matrix_secret_key;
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
        .add_matrix_account(
            "Homelab Matrix",
            "https://matrix.example.test",
            "@joe:example.test",
            "XBABELDEV1",
            "syt_matrix_access_token_secret",
            ContextKind::Personal,
        )
        .expect("add matrix");

    let saved = std::fs::read_to_string(&cfg_path).expect("read config");
    assert!(!saved.contains("syt_matrix_access_token_secret"));
    let reloaded = load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.matrix_accounts.len(), 1);
    assert_eq!(reloaded.matrix_accounts[0].id, account_key);
    assert_eq!(
        reloaded.matrix_accounts[0].homeserver_url,
        "https://matrix.example.test"
    );
    assert_eq!(reloaded.matrix_accounts[0].user_id, "@joe:example.test");
    assert_eq!(reloaded.matrix_accounts[0].device_id, "XBABELDEV1");
    assert!(reloaded.matrix_accounts[0].enabled);
    assert!(
        reloaded
            .accounts
            .iter()
            .any(|a| a.provider == ProviderKind::Matrix)
    );

    let account_id = reloaded.matrix_accounts[0].account_id.clone();
    let key = matrix_secret_key(&account_id, &account_key);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("syt_matrix_access_token_secret")
    );
    assert!(
        hub.has_chat_provider(&account_id),
        "live MatrixLiveChatProvider must attach on add"
    );
}
