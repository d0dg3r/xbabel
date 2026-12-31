use super::*;

#[test]
fn join_talk_event_uses_talk_account_and_mute_leave_work() {
    let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let muted = std::rc::Rc::new(std::cell::RefCell::new(false));
    let closed = std::rc::Rc::new(std::cell::RefCell::new(0));
    let stage = FakeStage {
        opened: std::rc::Rc::clone(&opened),
        muted: std::rc::Rc::clone(&muted),
        closed: std::rc::Rc::clone(&closed),
    };

    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot_with_stage(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(stage),
    )
    .expect("boot");
    hub.add_talk_account(
        "Work Talk",
        "https://cloud.work.lan",
        "joe",
        "app-token",
        ContextKind::Work,
    )
    .expect("talk account");
    let talk_account_id = hub.config().talk_accounts[0].account_id.clone();
    hub.store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-talk-join".into(),
            title: "Standup".into(),
            start_epoch_secs: 10_000,
            end_epoch_secs: 11_800,
            source_accounts: vec![talk_account_id.clone()],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::NextcloudTalk,
                url: "https://cloud.work.lan/apps/spreed/?call=abc".into(),
            }],
            ..UnifiedEvent::default()
        })
        .expect("seed");
    hub.refresh_from_store().expect("refresh");

    hub.join_event_meeting("ev-talk-join", 10_001)
        .expect("join");
    let active = hub.active_stage().expect("MeetingStage after join");
    assert_eq!(active.account_id, talk_account_id);
    assert_eq!(active.link.platform, MeetingPlatform::NextcloudTalk);
    hub.toggle_stage_mute().expect("mute");
    assert!(hub.active_stage().unwrap().muted);
    hub.leave_stage().expect("leave");
    assert!(hub.active_stage().is_none());
    assert_eq!(*closed.borrow(), 1);
}

#[test]
fn set_talk_account_enabled_toggles_without_wiping_app_password() {
    use xbabel_store::InMemorySecretStore;
    use xbabel_talk::talk_secret_key;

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
    let talk_id = hub
        .add_talk_account(
            "Talk",
            "https://cloud.example.lan",
            "joe",
            "keep-app-password-secret",
            ContextKind::Work,
        )
        .expect("add");
    hub.set_talk_account_enabled(&talk_id, false)
        .expect("disable");
    assert!(!hub.config().talk_accounts[0].enabled);
    let account_id = hub.config().talk_accounts[0].account_id.clone();
    let key = talk_secret_key(&account_id, &talk_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("keep-app-password-secret")
    );
    hub.set_talk_account_enabled(&talk_id, true)
        .expect("enable");
    assert!(hub.config().talk_accounts[0].enabled);
}

#[test]
fn add_talk_account_stores_app_password_in_secret_store_and_attaches_live_provider() {
    use xbabel_core::ProviderKind;
    use xbabel_store::{InMemorySecretStore, load_config};
    use xbabel_talk::talk_secret_key;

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
        .add_talk_account(
            "Homelab Talk",
            "https://cloud.example.lan",
            "joe",
            "abcd-efgh-app-password-secret",
            ContextKind::Work,
        )
        .expect("add talk");

    let saved = std::fs::read_to_string(&cfg_path).expect("read config");
    assert!(!saved.contains("abcd-efgh-app-password-secret"));
    let reloaded = load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.talk_accounts.len(), 1);
    assert_eq!(reloaded.talk_accounts[0].id, account_key);
    assert_eq!(
        reloaded.talk_accounts[0].base_url,
        "https://cloud.example.lan"
    );
    assert_eq!(reloaded.talk_accounts[0].username, "joe");
    assert!(reloaded.talk_accounts[0].enabled);
    assert!(
        reloaded
            .accounts
            .iter()
            .any(|a| a.provider == ProviderKind::NextcloudTalk)
    );

    let account_id = reloaded.talk_accounts[0].account_id.clone();
    let key = talk_secret_key(&account_id, &account_key);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("abcd-efgh-app-password-secret")
    );
    assert!(
        hub.has_chat_provider(&account_id),
        "live TalkHttpChatProvider must attach on add"
    );
}

#[test]
fn boot_reattaches_talk_chat_provider_from_saved_config_and_secret() {
    use xbabel_store::{InMemorySecretStore, load_config};
    use xbabel_talk::talk_secret_key;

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

    let talk_key = hub
        .add_talk_account(
            "Homelab Talk",
            "https://cloud.example.lan",
            "joe",
            "abcd-efgh-app-password-secret",
            ContextKind::Work,
        )
        .expect("add talk");

    let reloaded = load_config(&cfg_path).expect("reload");
    let account_id = reloaded.talk_accounts[0].account_id.clone();
    let secret_key = talk_secret_key(&account_id, &talk_key);
    let app_password = hub
        .secrets()
        .get_secret(&secret_key)
        .expect("get")
        .expect("stored");

    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(&secret_key, &app_password)
        .expect("seed secret");

    let store2 = SqliteHubStore::open_in_memory().expect("store");
    let hub2 = HubController::boot_with_secrets(
        reloaded,
        Some(cfg_path),
        Box::new(store2),
        Box::new(secrets),
    )
    .expect("reboot");

    assert!(
        hub2.has_chat_provider(&account_id),
        "TalkHttpChatProvider must re-attach after boot"
    );
    assert_eq!(
        hub2.session_use(&account_id),
        SessionUse::TeamsClient,
        "Talk session_use must be restored on boot"
    );
}

#[test]
fn talk_refresh_skips_disabled_accounts() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_talk::FakeTalkChatProvider;

    let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
    let talk_id = hub.config().talk_accounts[0].id.clone();
    let mut talk = FakeTalkChatProvider::new(talk_account.clone());
    talk.conversations = vec![ConversationSummary {
        id: "room-dm-token".into(),
        account_id: talk_account,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Talk Ada".into(),
        unread_count: 2,
        latest_line: "ping".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    hub.attach_chat_provider(Box::new(talk));
    hub.set_talk_account_enabled(&talk_id, false)
        .expect("disable");
    hub.refresh_live_inbox();
    assert!(hub.visible_conversations().is_empty());
}

#[test]
fn talk_refresh_upserts_conversations_into_visible_inbox() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_talk::FakeTalkChatProvider;

    let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
    let mut talk = FakeTalkChatProvider::new(talk_account.clone());
    talk.conversations = vec![
        ConversationSummary {
            id: "dm-token".into(),
            account_id: talk_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Talk Ada".into(),
            unread_count: 2,
            latest_line: "ping".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
        ConversationSummary {
            id: "group-token".into(),
            account_id: talk_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "Ops Gruppe".into(),
            unread_count: 1,
            latest_line: "agenda".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
    ];
    hub.attach_chat_provider(Box::new(talk));
    hub.refresh_live_inbox();

    let titles: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(titles, vec!["Ops Gruppe", "Talk Ada"]);
}

#[test]
fn talk_refresh_omits_public_and_changelog_rooms() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_talk::FakeTalkChatProvider;

    let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
    let mut talk = FakeTalkChatProvider::new(talk_account.clone());
    talk.conversations = vec![
        ConversationSummary {
            id: "dm".into(),
            account_id: talk_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
        ConversationSummary {
            id: "public-lobby".into(),
            account_id: talk_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Channel,
            title: "Öffentlicher Raum".into(),
            unread_count: 99,
            latest_line: "spam".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
        ConversationSummary {
            id: "changelog".into(),
            account_id: talk_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Channel,
            title: "Talk Changelog".into(),
            unread_count: 1,
            latest_line: "release".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
    ];
    hub.attach_chat_provider(Box::new(talk));
    hub.refresh_live_inbox();

    let titles: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|c| c.title.as_str())
        .collect();
    assert_eq!(titles, vec!["Ada"]);
}

#[test]
fn talk_open_conversation_loads_latest_page() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
    use xbabel_talk::FakeTalkChatProvider;

    let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
    let mut talk = FakeTalkChatProvider::new(talk_account.clone());
    talk.conversations = vec![ConversationSummary {
        id: "room-token-ada".into(),
        account_id: talk_account,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 2,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    talk.messages.insert(
        "room-token-ada".into(),
        vec![ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "msg-42".into(),
            body: "hello from talk".into(),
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
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(talk)));
    hub.refresh_live_inbox();

    hub.open_conversation("room-token-ada").expect("open");
    hub.settle_open_history();
    assert_eq!(hub.open_thread().unwrap().lines[0].body, "hello from talk");
}

#[test]
fn talk_open_conversation_marks_read_when_session_up() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
    use xbabel_talk::FakeTalkChatProvider;

    let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
    let mut talk = FakeTalkChatProvider::new(talk_account.clone());
    talk.conversations = vec![ConversationSummary {
        id: "room-token-ada".into(),
        account_id: talk_account,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 2,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    talk.messages.insert(
        "room-token-ada".into(),
        vec![ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "msg-42".into(),
            body: "hello from talk".into(),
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
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(talk)));
    hub.refresh_live_inbox();
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .find(|c| c.id == "room-token-ada")
            .unwrap()
            .unread_count,
        2
    );

    hub.open_conversation("room-token-ada").expect("open");
    hub.settle_open_history();
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .find(|c| c.id == "room-token-ada")
            .unwrap()
            .unread_count,
        0
    );
}

#[test]
fn talk_send_text_appends_to_open_conversation() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
    use xbabel_talk::FakeTalkChatProvider;

    let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
    let mut talk = FakeTalkChatProvider::new(talk_account.clone());
    talk.conversations = vec![ConversationSummary {
        id: "room-token-ada".into(),
        account_id: talk_account,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Talk Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    talk.messages.insert(
        "room-token-ada".into(),
        vec![ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "msg-1".into(),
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
    hub.attach_chat_provider(Box::new(talk));
    hub.refresh_live_inbox();
    hub.open_conversation("room-token-ada").expect("open");
    hub.send_conversation_text("room-token-ada", "pong")
        .expect("send");
    assert_eq!(
        hub.open_thread().unwrap().lines.last().unwrap().body,
        "pong"
    );
}

#[test]
fn talk_send_failure_shows_not_sent_and_keeps_list() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary, ProviderError};
    use xbabel_talk::FakeTalkChatProvider;

    let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
    let mut talk = FakeTalkChatProvider::new(talk_account.clone());
    talk.conversations = vec![ConversationSummary {
        id: "room-token-ada".into(),
        account_id: talk_account.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Talk Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    talk.messages.insert(
        "room-token-ada".into(),
        vec![ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "msg-1".into(),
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
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(talk)));
    hub.refresh_live_inbox();
    hub.open_conversation("room-token-ada").expect("open");
    assert_eq!(hub.visible_conversations().len(), 1);

    let mut failing = FakeTalkChatProvider::new(talk_account);
    failing.conversations = vec![ConversationSummary {
        id: "room-token-ada".into(),
        account_id: hub.config().talk_accounts[0].account_id.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Talk Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    failing.send_error = Some(ProviderError::new("talk send down"));
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(failing)));
    hub.send_conversation_text("room-token-ada", "again")
        .expect("send starts");
    hub.poll_chat_actions();
    let refused = hub.open_thread().unwrap().lines.last().unwrap().id.clone();
    assert!(hub.pending_message_offers_retry(&refused));
    assert_eq!(hub.visible_conversations().len(), 1);
}

#[test]
fn talk_offline_session_keeps_list_and_blocks_history() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_talk::FakeTalkChatProvider;

    let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
    let mut talk = FakeTalkChatProvider::new(talk_account.clone());
    talk.conversations = vec![ConversationSummary {
        id: "room-token-ada".into(),
        account_id: talk_account.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    hub.attach_chat_provider(Box::new(talk));
    hub.refresh_live_inbox();
    hub.call.session_use.insert(talk_account, SessionUse::Down);
    assert!(hub.open_conversation("room-token-ada").is_err());
    assert_eq!(hub.visible_conversations().len(), 1);
}

#[test]
fn talk_open_history_error_shows_could_not_load_and_keeps_list() {
    use xbabel_core::{ConversationKind, ConversationSummary, ProviderError};
    use xbabel_talk::FakeTalkChatProvider;

    let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
    let mut talk = FakeTalkChatProvider::new(talk_account.clone());
    talk.conversations = vec![ConversationSummary {
        id: "room-token-ada".into(),
        account_id: talk_account.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 3,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    talk.history_error = Some(ProviderError::new("talk history down"));
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(talk)));
    hub.refresh_live_inbox();
    assert_eq!(hub.visible_conversations().len(), 1);

    hub.open_conversation("room-token-ada").expect("open");
    hub.settle_open_history();
    assert_eq!(
        hub.open_history_mark(),
        Some(crate::controller::chats::HistoryMark::CouldNotLoad)
    );
    assert_eq!(hub.visible_conversations().len(), 1);
}

#[test]
fn talk_list_error_leaves_cached_conversations_intact() {
    use xbabel_core::{ConversationKind, ConversationSummary, ProviderError};
    use xbabel_talk::FakeTalkChatProvider;

    let (mut hub, talk_account) = boot_talk_hub(ContextKind::Work);
    let mut talk = FakeTalkChatProvider::new(talk_account.clone());
    talk.conversations = vec![ConversationSummary {
        id: "room-token-ada".into(),
        account_id: talk_account.clone(),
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
    hub.attach_chat_provider(Box::new(talk));
    hub.refresh_live_inbox();
    assert_eq!(hub.visible_conversations()[0].title, "Keep Me");

    let mut failing = FakeTalkChatProvider::new(talk_account);
    failing.list_error = Some(ProviderError::new("talk list down"));
    hub.attach_chat_provider(Box::new(failing));
    hub.refresh_live_inbox();
    assert_eq!(hub.chat_error(), Some("talk list down"));
    assert_eq!(hub.visible_conversations()[0].title, "Keep Me");
}
