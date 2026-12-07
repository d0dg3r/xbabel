use super::*;

#[test]
fn palette_heute_opens_today() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Calendar);
    let command = PaletteItem::Command {
        id: "cmd-jump-today",
        label: "Heute",
        hint: "Navigation",
        action: QuickCommand::JumpToday,
    };
    hub.execute_palette_item(&command, 1_700_000_000)
        .expect("execute heute");
    assert_eq!(hub.section(), HubSection::Today);
}

#[test]
fn palette_heute_command_is_labelled_heute() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let label = hub
        .search_palette("")
        .expect("palette")
        .into_iter()
        .find_map(|item| match item {
            PaletteItem::Command {
                action: QuickCommand::JumpToday,
                label,
                ..
            } => Some(label),
            _ => None,
        })
        .expect("heute command");
    assert_eq!(label, "Heute");
}

#[test]
fn palette_new_event_opens_the_calendar_editor() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert_eq!(hub.section(), HubSection::Today);
    let command = PaletteItem::Command {
        id: "cmd-new-event",
        label: "Neuer Termin",
        hint: "Kalender",
        action: QuickCommand::NewEvent,
    };
    let outcome = hub
        .execute_palette_item(&command, 1_700_000_000)
        .expect("execute new event");
    assert_eq!(
        (outcome, hub.section()),
        (PaletteOutcome::OpenNewEventEditor, HubSection::Calendar)
    );
}

#[test]
fn boots_cached_conversations_filters_by_context_and_keeps_palette_on_events() {
    use xbabel_core::{ConversationKind, ConversationSummary};

    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("work-teams".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("pers-teams".into()),
                display_name: "Personal".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    {
        let mut store = SqliteHubStore::open(&path).expect("open store");
        store
            .upsert_conversation(&ConversationSummary {
                id: "chat-ada".into(),
                account_id: AccountId("work-teams".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 2,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("upsert direct");
        store
            .upsert_conversation(&ConversationSummary {
                id: "chat-family".into(),
                account_id: AccountId("pers-teams".into()),
                context: ContextKind::Personal,
                kind: ConversationKind::Group,
                title: "Family".into(),
                unread_count: 0,
                latest_line: "Dinner?".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("upsert group");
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
            .expect("upsert bot");
        let channel = store.upsert_conversation(&ConversationSummary {
            id: "chan-general".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Channel,
            title: "General".into(),
            unread_count: 4,
            latest_line: "stand-up".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        assert!(channel.is_err(), "channels are not stored");
        let meeting = store.upsert_conversation(&ConversationSummary {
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
        });
        meeting.expect("meeting chat is stored");
    }

    let store = SqliteHubStore::open(&path).expect("reopen store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot hub");
    assert_eq!(
        hub.account_display_name(&AccountId("work-teams".into())),
        "Work"
    );
    let all = hub.visible_conversations();
    assert_eq!(
        all.iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada Lovelace", "Deploy bot", "Family", "Sprint meeting"]
    );
    assert_eq!(all[0].unread_count, 2);
    assert_eq!(all[0].latest_line, "Ship the hub");
    assert_eq!(all[0].kind, ConversationKind::Direct);

    hub.set_context_filter(ContextFilter::Work);
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada Lovelace", "Deploy bot", "Sprint meeting"]
    );
    hub.set_context_filter(ContextFilter::Personal);
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Family"]
    );

    for query in ["Ada Lovelace", "Ship the hub"] {
        let hits = hub.search_palette(query).expect("palette");
        assert!(
            hits.iter()
                .all(|item| matches!(item, PaletteItem::Command { .. })),
            "palette stays on events and commands for {query}"
        );
    }
}

#[test]
fn org_library_chat_palette_lists_the_cached_direct_not_its_latest_line() {
    use xbabel_core::{ConversationKind, ConversationSummary};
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
    hub.refresh_live_inbox();

    let ada = hub.search_palette("Ada Lovelace").expect("palette");
    assert!(
        ada.iter().any(|item| matches!(
            item,
            PaletteItem::Conversation { title, .. } if title == "Ada Lovelace"
        )),
        "cached Direct is a palette hit"
    );
    let latest = hub.search_palette("Ship the hub").expect("palette");
    assert!(
        latest
            .iter()
            .all(|item| !matches!(item, PaletteItem::Conversation { .. })),
        "latest line is not a palette hit"
    );
}

#[test]
fn command_palette_searches_events_offline_via_fts5_respecting_context() {
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("work-cal".into()),
                display_name: "Work".into(),
                provider: ProviderKind::ExternalPlugin("caldav".into()),
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("pers-cal".into()),
                display_name: "Personal".into(),
                provider: ProviderKind::ExternalPlugin("caldav".into()),
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };

    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let work_arch = UnifiedEvent {
        id: "ev-arch-work".into(),
        title: "Architecture Review".into(),
        start_epoch_secs: 30_000,
        end_epoch_secs: 33_600,
        source_accounts: vec![AccountId("work-cal".into())],
        ..UnifiedEvent::default()
    };
    let pers_arch = UnifiedEvent {
        id: "ev-arch-pers".into(),
        title: "Archery Practice".into(),
        start_epoch_secs: 40_000,
        end_epoch_secs: 43_600,
        source_accounts: vec![AccountId("pers-cal".into())],
        ..UnifiedEvent::default()
    };
    let lunch = UnifiedEvent {
        id: "ev-lunch".into(),
        title: "Team Lunch".into(),
        start_epoch_secs: 50_000,
        end_epoch_secs: 53_600,
        source_accounts: vec![AccountId("work-cal".into())],
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&work_arch).unwrap();
    store.upsert_unified_event(&pers_arch).unwrap();
    store.upsert_unified_event(&lunch).unwrap();

    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

    let all_hits = hub.search_palette("arch").expect("search all");
    let event_ids: Vec<&str> = all_hits
        .iter()
        .filter_map(|item| match item {
            PaletteItem::Event { event_id, .. } => Some(event_id.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(event_ids, vec!["ev-arch-work", "ev-arch-pers"]);

    hub.set_context_filter(ContextFilter::Work);
    let work_hits = hub.search_palette("arch").expect("search work");
    let work_ids: Vec<&str> = work_hits
        .iter()
        .filter_map(|item| match item {
            PaletteItem::Event { event_id, .. } => Some(event_id.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(work_ids, vec!["ev-arch-work"]);

    hub.set_context_filter(ContextFilter::Personal);
    let pers_hits = hub.search_palette("arch").expect("search personal");
    let pers_ids: Vec<&str> = pers_hits
        .iter()
        .filter_map(|item| match item {
            PaletteItem::Event { event_id, .. } => Some(event_id.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(pers_ids, vec!["ev-arch-pers"]);

    let sync_hits = hub.search_palette("sync").expect("search sync");
    assert!(sync_hits.iter().any(|item| matches!(
        item,
        PaletteItem::Command {
            action: QuickCommand::SyncNow,
            ..
        }
    )));

    let empty_hits = hub.search_palette("").expect("empty query");
    assert!(
        empty_hits
            .iter()
            .any(|i| matches!(i, PaletteItem::Command { .. }))
    );
    assert!(
        empty_hits
            .iter()
            .any(|i| matches!(i, PaletteItem::Event { .. }))
    );
}

#[test]
fn command_palette_selecting_event_jumps_anchor_date_and_opens_inspector() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let target_dt = Utc.with_ymd_and_hms(2026, 12, 18, 14, 0, 0).unwrap();
    let ev = UnifiedEvent {
        id: "ev-target".into(),
        title: "Year-End Retro".into(),
        start_epoch_secs: target_dt.timestamp(),
        end_epoch_secs: target_dt.timestamp() + 3600,
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&ev).unwrap();

    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Settings);
    hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());

    let hits = hub.search_palette("Retro").expect("search retro");
    let ev_item = hits
        .iter()
        .find(|item| matches!(item, PaletteItem::Event { event_id, .. } if event_id == "ev-target"))
        .expect("found target event");

    let outcome = hub
        .execute_palette_item(ev_item, target_dt.timestamp() - 1000)
        .expect("execute event item");
    assert_eq!(outcome, PaletteOutcome::JumpedToEvent("ev-target".into()));
    assert_eq!(hub.section(), HubSection::Calendar);
    assert_eq!(
        hub.anchor_date(),
        target_dt.with_timezone(&Local).date_naive()
    );
    assert_eq!(
        hub.selected_event().map(|e| e.id.as_str()),
        Some("ev-target")
    );
}

#[test]
fn command_palette_dispatches_quick_commands_including_join_next_meeting() {
    let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let muted = std::rc::Rc::new(std::cell::RefCell::new(false));
    let closed = std::rc::Rc::new(std::cell::RefCell::new(0));

    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let past_meeting = UnifiedEvent {
        id: "ev-past".into(),
        title: "Past Call".into(),
        start_epoch_secs: 1_000,
        end_epoch_secs: 2_000,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/past".into(),
        }],
        ..UnifiedEvent::default()
    };
    let next_no_link = UnifiedEvent {
        id: "ev-no-link".into(),
        title: "Focus Block".into(),
        start_epoch_secs: 10_100,
        end_epoch_secs: 11_000,
        ..UnifiedEvent::default()
    };
    let next_meeting = UnifiedEvent {
        id: "ev-next".into(),
        title: "Next Sprint Call".into(),
        start_epoch_secs: 10_300,
        end_epoch_secs: 11_500,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::GoogleMeet,
            url: "https://meet.google.com/abc-defg-hij".into(),
        }],
        ..UnifiedEvent::default()
    };
    let later_meeting = UnifiedEvent {
        id: "ev-later".into(),
        title: "Later Sync".into(),
        start_epoch_secs: 12_000,
        end_epoch_secs: 13_000,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/later".into(),
        }],
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&past_meeting).unwrap();
    store.upsert_unified_event(&next_no_link).unwrap();
    store.upsert_unified_event(&next_meeting).unwrap();
    store.upsert_unified_event(&later_meeting).unwrap();

    let stage = FakeStage {
        opened: std::rc::Rc::clone(&opened),
        muted,
        closed,
    };
    let mut hub = HubController::boot_with_stage(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(stage),
    )
    .expect("boot with stage");

    let join_cmd = PaletteItem::Command {
        id: "cmd-join-next",
        label: "Nächstes Meeting beitreten",
        hint: "Smart-Join",
        action: QuickCommand::JoinNextMeeting,
    };
    assert_eq!(
        hub.execute_palette_item(&join_cmd, 10_000).unwrap(),
        PaletteOutcome::JoinedMeeting("ev-next".into())
    );
    assert_eq!(
        hub.active_stage().map(|s| s.event_id.as_str()),
        Some("ev-next")
    );

    let switch_cmd = PaletteItem::Command {
        id: "cmd-ctx-work",
        label: "Kontext: Arbeit",
        hint: "Kontext",
        action: QuickCommand::SwitchContext(ContextFilter::Work),
    };
    assert_eq!(
        hub.execute_palette_item(&switch_cmd, 10_000).unwrap(),
        PaletteOutcome::SwitchedContext(ContextFilter::Work)
    );
    assert_eq!(hub.context_filter(), ContextFilter::Work);

    let sync_cmd = PaletteItem::Command {
        id: "cmd-sync",
        label: "Jetzt syncen",
        hint: "Kalender",
        action: QuickCommand::SyncNow,
    };
    assert_eq!(
        hub.execute_palette_item(&sync_cmd, 10_000).unwrap(),
        PaletteOutcome::TriggerSync
    );

    let new_cmd = PaletteItem::Command {
        id: "cmd-new",
        label: "Neuer Termin",
        hint: "Kalender",
        action: QuickCommand::NewEvent,
    };
    assert_eq!(
        hub.execute_palette_item(&new_cmd, 10_000).unwrap(),
        PaletteOutcome::OpenNewEventEditor
    );

    let today_cmd = PaletteItem::Command {
        id: "cmd-today",
        label: "Heute",
        hint: "Navigation",
        action: QuickCommand::JumpToday,
    };
    assert_eq!(
        hub.execute_palette_item(&today_cmd, 10_000).unwrap(),
        PaletteOutcome::JumpedToday
    );
}

#[test]
fn hub_palette_finds_a_loaded_conversation_and_the_unified_event() {
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-sprint".into(),
            ical_uid: None,
            title: "Sprint Planning".into(),
            start_epoch_secs: 100,
            end_epoch_secs: 200,
            source_accounts: vec![AccountId("teams-org".into())],
            meeting_links: vec![],
            ..UnifiedEvent::default()
        })
        .expect("upsert event");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(paged_chat(
        "teams-org",
        vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:grace@unq.gbl.spaces",
                "Grace Hopper",
                ConversationKind::Direct,
            )],
        ],
    )));
    hub.refresh_live_inbox();
    hub.load_more_conversations();

    let chats = hub.search_palette("Grace Hopper").expect("palette");
    assert!(
        chats.iter().any(|item| matches!(
            item,
            PaletteItem::Conversation { title, .. } if title == "Grace Hopper"
        )),
        "a loaded Conversation is a palette hit"
    );
    let events = hub.search_palette("Sprint Planning").expect("palette");
    assert!(
        events.iter().any(|item| matches!(
            item,
            PaletteItem::Event { title, .. } if title == "Sprint Planning"
        )),
        "palette still finds UnifiedEvents"
    );
}
