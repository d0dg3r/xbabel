use super::*;

#[test]
fn connects_dual_teams_org_and_personal_accounts_and_routes_join_to_matching_partition() {
    use xbabel_teams::TeamsAccountKind;

    let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let muted = std::rc::Rc::new(std::cell::RefCell::new(false));
    let closed = std::rc::Rc::new(std::cell::RefCell::new(0));

    let dir = tempfile::tempdir().expect("tempdir");
    let config_path = dir.path().join("config.toml");
    let mut store = SqliteHubStore::open_in_memory().expect("open store");

    let org_ev = UnifiedEvent {
        id: "ev-teams-org".into(),
        title: "Enterprise Townhall".into(),
        start_epoch_secs: 10_000,
        end_epoch_secs: 11_800,
        source_accounts: vec![AccountId("cal:work".into())],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Teams,
            url: "https://teams.microsoft.com/l/meetup-join/org-room".into(),
        }],
        ..UnifiedEvent::default()
    };
    let pers_ev = UnifiedEvent {
        id: "ev-teams-pers".into(),
        title: "Family Weekend Catchup".into(),
        start_epoch_secs: 20_000,
        end_epoch_secs: 21_800,
        source_accounts: vec![AccountId("cal:pers".into())],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Teams,
            url: "https://teams.live.com/meet/pers-room".into(),
        }],
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&org_ev).unwrap();
    store.upsert_unified_event(&pers_ev).unwrap();

    let stage = FakeStage {
        opened: std::rc::Rc::clone(&opened),
        muted,
        closed,
    };
    let mut hub = HubController::boot_with_stage(
        HubConfig {
            accounts: vec![
                AccountConfig {
                    id: AccountId("cal:work".into()),
                    display_name: "Cal Work".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("cal:pers".into()),
                    display_name: "Cal Pers".into(),
                    provider: ProviderKind::ExternalPlugin("caldav".into()),
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        },
        Some(config_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(stage),
    )
    .expect("boot with stage");

    let org_spec = hub
        .add_teams_account("Teams Contoso", TeamsAccountKind::Org, ContextKind::Work)
        .expect("add teams org");
    let pers_spec = hub
        .add_teams_account(
            "Teams Privat",
            TeamsAccountKind::Personal,
            ContextKind::Personal,
        )
        .expect("add teams personal");

    assert!(org_spec.account_id.0.starts_with("teams:org:"));
    assert!(pers_spec.account_id.0.starts_with("teams:personal:"));
    assert_ne!(org_spec.partition_name, pers_spec.partition_name);

    let cfg_raw = std::fs::read_to_string(&config_path).unwrap();
    assert!(!cfg_raw.contains("msal.cache.encryption"));

    hub.join_event_meeting("ev-teams-org", 10_000).unwrap();
    hub.join_event_meeting("ev-teams-pers", 20_000).unwrap();

    let joins = opened.borrow();
    assert_eq!(joins.len(), 2);
    assert_eq!(joins[0].0, org_spec.account_id);
    assert_eq!(joins[0].1, ContextKind::Work);
    assert_eq!(joins[1].0, pers_spec.account_id);
    assert_eq!(joins[1].1, ContextKind::Personal);
}

#[test]
fn removing_an_account_drops_its_sources_secret_and_cache() {
    use xbabel_core::outlook_graph_secret_key;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let db_path = dir.path().join("hub.sqlite");
    let store = SqliteHubStore::open(&db_path).expect("db");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let teams = hub
        .add_teams_account("joe@example.org", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams");
    let _ics = hub
        .add_ics_source(
            "Feiertage",
            "https://example.test/holidays.ics",
            ContextKind::Personal,
            "#2DD4BF",
        )
        .expect("ics");
    hub.secrets_mut()
        .set_secret(&outlook_graph_secret_key(&teams.account_id), "graph-token")
        .expect("secret");
    hub.store
        .upsert_conversation(&chat_summary(
            "ada",
            &teams.account_id.0,
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            1,
            "hi",
        ))
        .expect("chat");
    hub.store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-teams".into(),
            title: "Teams Standup".into(),
            start_epoch_secs: 10,
            end_epoch_secs: 20,
            source_accounts: vec![teams.account_id.clone()],
            source_ids: vec!["src-teams".into()],
            ..UnifiedEvent::default()
        })
        .expect("teams event");
    hub.store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-ics".into(),
            title: "Feiertag".into(),
            start_epoch_secs: 30,
            end_epoch_secs: 40,
            source_accounts: vec![AccountId("ics-2".into())],
            ..UnifiedEvent::default()
        })
        .expect("ics event");
    hub.set_context_default_calendar(ContextKind::Work, Some("src-teams-1".into()))
        .expect("default");

    hub.remove_account(&teams.account_id).expect("remove");

    assert!(
        hub.config()
            .accounts
            .iter()
            .all(|account| account.id != teams.account_id)
    );
    assert!(
        hub.config()
            .calendar_sources
            .iter()
            .all(|source| source.account_id != teams.account_id)
    );
    assert!(
        hub.config()
            .accounts
            .iter()
            .any(|account| account.display_name == "Feiertage")
    );
    assert!(hub.config().work_default_calendar_id.is_none());
    assert!(
        hub.secrets()
            .get_secret(&outlook_graph_secret_key(&teams.account_id))
            .expect("read")
            .is_none()
    );
    assert!(hub.visible_conversations().is_empty());
    let titles: Vec<_> = hub
        .visible_events()
        .iter()
        .map(|event| event.title.as_str())
        .collect();
    assert_eq!(titles, vec!["Feiertag"]);

    let reloaded = xbabel_store::load_config(&cfg_path).expect("reload config");
    assert!(
        reloaded
            .accounts
            .iter()
            .all(|account| account.id != teams.account_id)
    );
    let reopened = SqliteHubStore::open(&db_path).expect("reopen");
    assert!(reopened.list_conversations().expect("chats").is_empty());
    let events = reopened.list_events_in_range(0, 100).expect("events");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].title, "Feiertag");
}

#[test]
fn add_imap_mail_source_stores_password_in_secret_store_not_config() {
    use xbabel_core::MailSourceKind;
    use xbabel_mail::imap_secret_key;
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

    let source_id = hub
        .add_imap_mail_source(
            "Privat IMAP",
            "imap.example.test",
            "joe@example.test",
            "app-password-secret",
            ContextKind::Personal,
            Some(993),
        )
        .expect("add imap");

    let saved = std::fs::read_to_string(&cfg_path).expect("read config");
    assert!(!saved.contains("app-password-secret"));
    let reloaded = load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.mail_sources.len(), 1);
    assert_eq!(reloaded.mail_sources[0].id, source_id);
    assert_eq!(reloaded.mail_sources[0].kind, MailSourceKind::Imap);
    assert_eq!(reloaded.mail_sources[0].url, "imap.example.test");
    assert_eq!(reloaded.mail_sources[0].imap_port, Some(993));

    let account_id = reloaded.mail_sources[0].account_id.clone();
    let key = imap_secret_key(&account_id, &source_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("app-password-secret")
    );
}

#[test]
fn english_teams_start_failure_keeps_the_teams_name() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.teams_start_failed(), "Teams failed to start");
}

#[test]
fn german_teams_start_failure_keeps_the_teams_name() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(hub.teams_start_failed(), "Teams Start fehlgeschlagen");
}

#[test]
fn english_microphone_label_is_microphone() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.meeting_stage_microphone_label(), "Microphone");
}

#[test]
fn german_microphone_label_is_mikrofon() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(hub.meeting_stage_microphone_label(), "Mikrofon");
}

#[test]
fn shortcuts_stay_mute_answer_and_hangup_and_ctrl_k_stays_unbound() {
    use xbabel_core::{HotkeyId, RecordingHotkeys, TrayPointer, tray_pointer_decision};

    let keys = RecordingHotkeys::default();
    let (mut hub, _, _) = boot_sip_hub();
    hub.attach_hotkeys(Box::new(keys.clone()));
    hub.install_default_call_hotkeys().expect("install");
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));
    let bindings = keys.bindings();
    assert_eq!(
        bindings
            .iter()
            .map(|binding| binding.id)
            .collect::<Vec<_>>(),
        vec![HotkeyId::Mute, HotkeyId::Answer, HotkeyId::Hangup]
    );
    assert!(bindings.iter().all(|binding| binding.chord != "Ctrl+K"));
}

#[test]
fn middle_click_leaves_the_window_and_the_section() {
    use xbabel_core::{TrayPointer, tray_pointer_decision};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Drafts);
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Middle));
    assert!(hub.hub_window_visible());
    assert_eq!(hub.section(), HubSection::Drafts);
}

#[test]
fn right_click_leaves_the_window_and_the_section() {
    use xbabel_core::{TrayPointer, tray_pointer_decision};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Calendar);
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Right));
    assert!(!hub.hub_window_visible());
    assert_eq!(hub.section(), HubSection::Calendar);
}

#[test]
fn showing_leaves_the_hub_section() {
    use xbabel_core::{TrayPointer, tray_pointer_decision};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Calls);
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));
    assert!(!hub.hub_window_visible());
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Left { focused: false }));
    assert!(hub.hub_window_visible());
    assert_eq!(hub.section(), HubSection::Calls);
}

#[test]
fn hiding_leaves_the_hub_section() {
    use xbabel_core::{TrayPointer, TrayPointerDecision, tray_pointer_decision};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Settings);
    let decision = tray_pointer_decision(TrayPointer::Left { focused: true });
    assert_eq!(decision, TrayPointerDecision::Hide);
    hub.apply_window_visibility(decision);
    assert_eq!(hub.section(), HubSection::Settings);
    assert!(!hub.hub_window_visible());
}

#[test]
fn the_hub_starts_with_the_window_visible() {
    use xbabel_core::RecordingTray;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert!(hub.hub_window_visible());
    hub.attach_tray(Box::new(RecordingTray::default()));
    hub.sync_tray();
    assert!(hub.hub_window_visible());
}

#[test]
fn global_hotkeys_dispatch_mute_answer_hangup_without_stealing_ctrl_k() {
    use xbabel_core::{HotkeyId, RecordingHotkeys};

    let keys = RecordingHotkeys::default();
    let (mut hub, _, account_id) = boot_sip_hub();
    hub.attach_hotkeys(Box::new(keys.clone()));
    hub.install_default_call_hotkeys().expect("install");
    let bindings = keys.bindings();
    assert!(
        bindings
            .iter()
            .any(|b| b.id == HotkeyId::Mute && b.chord != "Ctrl+K")
    );
    assert!(bindings.iter().all(|b| b.chord != "Ctrl+K"));

    hub.receive_incoming_call(&account_id, 10);
    hub.dispatch_hotkey(HotkeyId::Answer).expect("answer");
    assert_eq!(
        hub.call_banner().map(|b| b.state),
        Some(CallState::Connected)
    );
    hub.dispatch_hotkey(HotkeyId::Mute).expect("mute");
    hub.dispatch_hotkey(HotkeyId::Hangup).expect("hangup");
    assert!(hub.call_banner().is_none());
    let fired = keys.fired();
    assert!(fired.contains(&HotkeyId::Answer));
    assert!(fired.contains(&HotkeyId::Mute));
    assert!(fired.contains(&HotkeyId::Hangup));
}

#[test]
fn hub_refresh_shows_the_conversation_list_without_a_page_number() {
    struct ListedChat {
        account_id: AccountId,
    }

    impl ChatProvider for ListedChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:bea@unq.gbl.spaces",
                "Bea",
                ConversationKind::Direct,
            )])
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )])
        }

        fn has_conversation_list(&self) -> bool {
            true
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(ListedChat {
        account_id: AccountId("teams-org".into()),
    }));
    hub.refresh_live_inbox();

    assert_eq!(visible_titles(&hub), vec!["Ada Lovelace".to_string()]);
}

#[test]
fn hub_load_more_asks_for_older_conversations_without_a_page_number() {
    struct OlderChat {
        account_id: AccountId,
    }

    impl ChatProvider for OlderChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )])
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.list_conversations()
        }

        fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:grace@unq.gbl.spaces",
                "Grace Hopper",
                ConversationKind::Direct,
            )])
        }

        fn has_older_conversations(&self) -> bool {
            true
        }

        fn has_conversation_list(&self) -> bool {
            true
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(OlderChat {
        account_id: AccountId("teams-org".into()),
    }));
    hub.refresh_live_inbox();
    hub.load_more_conversations();

    assert_eq!(
        visible_titles(&hub),
        vec!["Ada Lovelace".to_string(), "Grace Hopper".to_string()]
    );
}

#[test]
fn hub_asks_for_the_list_the_open_stream_and_load_more_without_a_page_number() {
    struct AskedChat {
        account_id: AccountId,
    }

    impl ChatProvider for AskedChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "From List",
                ConversationKind::Direct,
            )])
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )])
        }

        fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:grace@unq.gbl.spaces",
                "Grace Hopper",
                ConversationKind::Direct,
            )])
        }

        fn has_older_conversations(&self) -> bool {
            true
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(vec![ChatLine::plain("latest", "newest only")])
        }

        fn open_stream(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(vec![
                ChatLine::plain("older", "earlier line"),
                ChatLine::plain("latest", "newest line"),
            ])
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(AskedChat {
        account_id: AccountId("teams-org".into()),
    })));
    hub.refresh_live_inbox();
    assert_eq!(visible_titles(&hub), vec!["Ada Lovelace".to_string()]);

    hub.open_conversation("19:ada@unq.gbl.spaces")
        .expect("open");
    hub.settle_open_history();
    let lines = hub
        .open_thread()
        .expect("open stream")
        .lines
        .iter()
        .map(|line| line.body.as_str())
        .collect::<Vec<_>>();
    assert_eq!(lines, vec!["earlier line", "newest line"]);

    hub.load_more_conversations();
    assert_eq!(
        visible_titles(&hub),
        vec!["Ada Lovelace".to_string(), "Grace Hopper".to_string()]
    );
}

#[test]
fn hub_replaces_the_conversation_list_when_the_snapshot_is_empty() {
    use std::sync::atomic::{AtomicU32, Ordering};

    struct RefreshingChat {
        account_id: AccountId,
        fetches: AtomicU32,
    }

    impl ChatProvider for RefreshingChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(Vec::new())
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            let fetch = self.fetches.fetch_add(1, Ordering::AcqRel);
            if fetch == 0 {
                return Ok(vec![archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:ada@unq.gbl.spaces",
                    "Ada Lovelace",
                    ConversationKind::Direct,
                )]);
            }
            Ok(Vec::new())
        }

        fn has_conversation_list(&self) -> bool {
            true
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(RefreshingChat {
        account_id: AccountId("teams-org".into()),
        fetches: AtomicU32::new(0),
    }));
    hub.refresh_live_inbox();
    assert_eq!(visible_titles(&hub), vec!["Ada Lovelace".to_string()]);
    hub.refresh_live_inbox();
    assert_eq!(visible_titles(&hub), Vec::<String>::new());
}

#[test]
fn hub_open_shows_the_stream_without_a_page_number() {
    struct StreamChat {
        account_id: AccountId,
    }

    impl ChatProvider for StreamChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )])
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.list_conversations()
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(vec![ChatLine::plain("latest", "newest only")])
        }

        fn open_stream(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(vec![
                ChatLine::plain("older", "earlier line"),
                ChatLine::plain("latest", "newest line"),
            ])
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(
        StreamChat {
            account_id: AccountId("teams-org".into()),
        },
    )));
    hub.refresh_live_inbox();
    hub.open_conversation("19:ada@unq.gbl.spaces")
        .expect("open");
    hub.settle_open_history();

    let lines = hub
        .open_thread()
        .expect("open stream")
        .lines
        .iter()
        .map(|line| line.body.as_str())
        .collect::<Vec<_>>();
    assert_eq!(lines, vec!["earlier line", "newest line"]);
}

#[test]
fn hub_walk_asks_for_older_conversations_without_a_page_number() {
    struct WalkingChat {
        account_id: AccountId,
        walked: std::sync::atomic::AtomicBool,
        walk: WalkAtOnce,
    }

    impl ChatProvider for WalkingChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-1@unq.gbl.spaces",
                "Archive 1",
                ConversationKind::Direct,
            )])
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.list_conversations()
        }

        fn syncs_older_conversation_pages(&self) -> bool {
            true
        }

        fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.walked
                .store(true, std::sync::atomic::Ordering::Release);
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-2@unq.gbl.spaces",
                "Archive 2",
                ConversationKind::Direct,
            )])
        }

        fn has_older_conversations(&self) -> bool {
            !self.walked.load(std::sync::atomic::Ordering::Acquire)
        }

        fn has_conversation_list(&self) -> bool {
            true
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        walks_at_once!();
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(WalkingChat {
        account_id: AccountId("teams-org".into()),
        walked: std::sync::atomic::AtomicBool::new(false),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();
    assert_eq!(
        hub.older_chats_label(),
        Some("Ältere Chats werden geladen…")
    );
    hub.continue_older_conversations();

    assert_eq!(
        visible_titles(&hub),
        vec!["Archive 1".to_string(), "Archive 2".to_string()]
    );
    assert_eq!(hub.older_chats_label(), None);
}

#[test]
fn hub_tick_asks_for_older_conversations_without_a_page_number() {
    struct WalkingChat {
        account_id: AccountId,
        walked: std::sync::atomic::AtomicBool,
        walk: WalkAtOnce,
    }

    impl ChatProvider for WalkingChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-1@unq.gbl.spaces",
                "Archive 1",
                ConversationKind::Direct,
            )])
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.list_conversations()
        }

        fn syncs_older_conversation_pages(&self) -> bool {
            true
        }

        fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.walked
                .store(true, std::sync::atomic::Ordering::Release);
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-2@unq.gbl.spaces",
                "Archive 2",
                ConversationKind::Direct,
            )])
        }

        fn has_older_conversations(&self) -> bool {
            !self.walked.load(std::sync::atomic::Ordering::Acquire)
        }

        fn has_conversation_list(&self) -> bool {
            true
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        walks_at_once!();
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(WalkingChat {
        account_id: AccountId("teams-org".into()),
        walked: std::sync::atomic::AtomicBool::new(false),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();
    hub.ask_conversation_list();

    assert_eq!(
        visible_titles(&hub),
        vec!["Archive 1".to_string(), "Archive 2".to_string()]
    );
}

#[test]
fn the_one_second_tick_asks_the_hub_for_the_conversation_list() {
    let main = include_str!("../../main.rs");
    let timer = main
        .split("timer(StdDuration::from_secs(1))")
        .nth(1)
        .expect("one-second tick");
    assert!(timer.contains("hub_tick(ticks, cx)"));
    let tick = include_str!("../../hub_tick.rs")
        .split("fn hub_tick(")
        .nth(1)
        .expect("tick body")
        .split("personal_listing_poll_due")
        .next()
        .expect("tick body");
    assert!(tick.contains("ask_conversation_list()"));
    assert!(!tick.contains("continue_older_conversations"));
}

#[test]
fn the_one_second_tick_refreshes_the_stream_and_the_search() {
    let main = include_str!("../../main.rs");
    let timer = main
        .split("timer(StdDuration::from_secs(1))")
        .nth(1)
        .expect("one-second tick");
    assert!(timer.contains("hub_tick(ticks, cx)"));
    let tick = include_str!("../../hub_tick.rs")
        .split("fn hub_tick(")
        .nth(1)
        .expect("tick body")
        .split("personal_listing_poll_due")
        .next()
        .expect("tick body");
    assert!(tick.contains("refresh_stream("));
    assert!(tick.contains("refresh_search("));
    assert!(tick.contains("ask_conversation_list()"));
    assert!(!tick.contains("older_chats_label()"));
    assert!(!tick.contains("conversation_pages_listed"));
}
