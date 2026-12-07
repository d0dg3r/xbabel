use super::*;

#[test]
fn english_today_slot_names_an_incoming_call() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("personal".into()),
            display_name: "Privat".into(),
            provider: ProviderKind::TeamsPersonal,
            context: ContextKind::Personal,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    hub.receive_incoming_call(&AccountId("personal".into()), 10);
    match hub.today_slot(now) {
        super::TodaySlot::Call { label, .. } => {
            assert_eq!(label, "Call incoming · Privat");
        }
        other => panic!("expected a call slot, got {other:?}"),
    }
}

#[test]
fn today_starts_with_no_selected_unified_event() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));

    assert_eq!(hub.section(), HubSection::Today);
    assert!(hub.selected_event().is_none());
}

#[test]
fn selecting_an_agenda_row_selects_that_unified_event() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    hub.cached_events
        .push(timed_event("review", "Review", 14, 0));

    let planung = hub
        .today_agenda(now)
        .into_iter()
        .find(|row| row.title == "Planung")
        .expect("planung row");
    hub.select_event(&planung.event_id);

    assert_eq!(
        hub.selected_event().map(|ev| ev.id.as_str()),
        Some("planung")
    );
}

#[test]
fn selecting_an_agenda_row_keeps_the_unread_column() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    hub.cached_conversations.push(ConversationSummary {
        id: "chat".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ungelesen".into(),
        unread_count: 2,
        latest_line: "ping".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.select_event("planung");

    let titles: Vec<String> = hub
        .today_unread_column()
        .rows
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Ungelesen".to_string()]);
}

#[test]
fn today_unread_row_omits_direct_participant_email() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work".into()),
            display_name: "Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "chat-ada".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 1,
        latest_line: "Ship the hub".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@example.com".into()),
        direct_participant_id: None,
    });

    let row = hub
        .today_unread_column()
        .rows
        .into_iter()
        .next()
        .expect("unread row");
    assert_eq!(row.title, "Ada");
    assert_eq!(
        row.direct_participant_email.as_deref(),
        Some("ada@example.com")
    );
    assert_eq!(row.latest_line, "Ship the hub");
    assert_eq!(row.account_badge, "Work");
    assert!(!row.title.contains("ada@example.com"));
    assert!(!row.account_badge.contains("ada@example.com"));
}

#[test]
fn zur_agenda_clears_the_today_selection() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    hub.select_event("planung");

    hub.clear_today_selection();

    assert!(hub.selected_event().is_none());
}

#[test]
fn escape_clears_the_today_selection_while_the_palette_is_closed() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    hub.select_event("planung");

    hub.on_today_escape(false);

    assert!(hub.selected_event().is_none());
}

#[test]
fn escape_keeps_the_today_selection_while_the_palette_is_open() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    hub.select_event("planung");

    hub.on_today_escape(true);

    assert_eq!(
        hub.selected_event().map(|ev| ev.id.as_str()),
        Some("planung")
    );
}

#[test]
fn leaving_today_clears_the_selection() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    hub.select_event("planung");

    hub.set_section(HubSection::Calendar);

    assert_eq!(hub.section(), HubSection::Calendar);
    assert!(hub.selected_event().is_none());
}

#[test]
fn returning_to_today_clears_a_calendar_selection() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    hub.set_section(HubSection::Calendar);
    hub.select_event("planung");

    hub.set_section(HubSection::Today);

    assert_eq!(hub.section(), HubSection::Today);
    assert!(hub.selected_event().is_none());
}

#[test]
fn palette_heute_opens_today_with_nothing_selected() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    hub.set_section(HubSection::Calendar);
    hub.select_event("planung");
    let command = PaletteItem::Command {
        id: "cmd-jump-today",
        label: "Heute",
        hint: "Navigation",
        action: QuickCommand::JumpToday,
    };

    hub.execute_palette_item(&command, 1_700_000_000)
        .expect("execute heute");

    assert_eq!(hub.section(), HubSection::Today);
    assert!(hub.selected_event().is_none());
}

#[test]
fn palette_new_event_leaves_today_with_nothing_selected() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    hub.select_event("planung");
    let command = PaletteItem::Command {
        id: "cmd-new-event",
        label: "Neuer Termin",
        hint: "Kalender",
        action: QuickCommand::NewEvent,
    };

    hub.execute_palette_item(&command, 1_700_000_000)
        .expect("execute new event");

    assert_eq!(hub.section(), HubSection::Calendar);
    assert!(hub.selected_event().is_none());
}

#[test]
fn finishing_a_connected_call_leaves_today_with_nothing_selected() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    hub.select_event("planung");
    hub.cached_conversations.push(direct_chat("ada", "work"));
    hub.note_live_session(AccountId("work".into()), 9222);
    hub.attach_call_provider(Box::new(ReportedCall {
        account_id: AccountId("work".into()),
        state: CallState::Connected,
    }));

    hub.place_call("ada").expect("connect");

    assert_eq!(hub.section(), HubSection::Calls);
    assert!(hub.selected_event().is_none());
}

#[test]
fn palette_event_jump_then_heute_shows_the_agenda() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    hub.cached_events.push(timed_event("retro", "Retro", 11, 0));
    hub.select_event("planung");
    let jump = PaletteItem::Event {
        event_id: "retro".into(),
        title: "Retro".into(),
        subtitle: String::new(),
        has_meeting_link: false,
    };

    hub.execute_palette_item(&jump, 1_700_000_000)
        .expect("jump");
    assert_eq!(hub.section(), HubSection::Calendar);
    assert_eq!(hub.selected_event().map(|ev| ev.id.as_str()), Some("retro"));

    let heute = PaletteItem::Command {
        id: "cmd-jump-today",
        label: "Heute",
        hint: "Navigation",
        action: QuickCommand::JumpToday,
    };
    hub.execute_palette_item(&heute, 1_700_000_000)
        .expect("heute");

    assert_eq!(hub.section(), HubSection::Today);
    assert!(hub.selected_event().is_none());
}

#[test]
fn palette_join_next_then_heute_shows_the_agenda() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 18, 0, 0)
        .single()
        .expect("now");
    hub.cached_events
        .push(timed_event("planung", "Planung", 9, 0));
    let mut tomorrow = timed_on("morgen", "Morgen", 2026, 6, 16, 9, 0);
    tomorrow.meeting_links = vec![join_link("https://meet.jit.si/morgen")];
    hub.cached_events.push(tomorrow);
    hub.select_event("planung");
    let join_cmd = PaletteItem::Command {
        id: "cmd-join-next",
        label: "Nächstes Meeting beitreten",
        hint: "Smart-Join",
        action: QuickCommand::JoinNextMeeting,
    };

    hub.execute_palette_item(&join_cmd, now.timestamp())
        .expect("join next");
    assert_eq!(hub.section(), HubSection::Calendar);
    assert_eq!(
        hub.selected_event().map(|ev| ev.id.as_str()),
        Some("morgen")
    );

    let heute = PaletteItem::Command {
        id: "cmd-jump-today",
        label: "Heute",
        hint: "Navigation",
        action: QuickCommand::JumpToday,
    };
    hub.execute_palette_item(&heute, now.timestamp())
        .expect("heute");

    assert_eq!(hub.section(), HubSection::Today);
    assert!(hub.selected_event().is_none());
}

#[test]
fn context_change_clears_the_selection_when_the_event_is_hidden() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("personal".into()),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    push_timed(&mut hub, "arbeit", "Arbeit", (2026, 6, 15, 9, 0), "work");
    push_timed(
        &mut hub,
        "privat",
        "Privat",
        (2026, 6, 15, 10, 0),
        "personal",
    );
    hub.select_event("privat");

    hub.set_context_filter(ContextFilter::Work);

    assert!(hub.selected_event().is_none());
}

#[test]
fn timed_unified_event_ending_now_offers_no_join() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut review = timed_event("review", "Review", 9, 0);
    review.end_epoch_secs = now.timestamp();
    review.meeting_links = vec![join_link("https://meet.jit.si/review")];
    hub.cached_events.push(review);
    hub.select_event("review");

    assert!(!hub.selected_event_offers_join(now));
}

#[test]
fn all_day_unified_event_with_a_join_target_offers_join_during_that_local_day() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 18, 0, 0)
        .single()
        .expect("now");
    let mut block = all_day_event("block", "Block");
    block.meeting_links = vec![join_link("https://meet.jit.si/block")];
    hub.cached_events.push(block);
    hub.select_event("block");

    assert!(hub.selected_event_offers_join(now));
}

#[test]
fn all_day_unified_event_offers_no_join_once_that_local_day_has_ended() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 16, 0, 30, 0)
        .single()
        .expect("next day");
    let mut block = all_day_event("block", "Block");
    block.meeting_links = vec![join_link("https://meet.jit.si/block")];
    hub.cached_events.push(block);
    hub.select_event("block");

    assert!(!hub.selected_event_offers_join(now));
}

#[test]
fn all_day_unified_event_without_a_join_target_offers_no_join() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    hub.cached_events.push(all_day_event("block", "Block"));
    hub.select_event("block");

    assert!(!hub.selected_event_offers_join(now));
}

#[test]
fn timed_unified_event_still_ending_after_now_offers_join() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let mut planung = timed_event("planung", "Planung", 14, 0);
    planung.meeting_links = vec![join_link("https://meet.jit.si/planung")];
    hub.cached_events.push(planung);
    hub.select_event("planung");

    assert!(hub.selected_event_offers_join(now));
}

#[test]
fn timed_unified_event_without_a_join_target_offers_no_join() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    hub.cached_events.push(timed_event("fokus", "Fokus", 14, 0));
    hub.select_event("fokus");

    assert!(!hub.selected_event_offers_join(now));
}

#[test]
fn joining_the_selected_unified_event_stays_on_today_and_keeps_the_selection() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let mut planung = timed_event("planung", "Planung", 14, 0);
    planung.meeting_links = vec![join_link("https://meet.jit.si/planung")];
    hub.cached_events.push(planung);
    hub.select_event("planung");

    hub.join_event_meeting("planung", now.timestamp())
        .expect("join");

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.selected_event().map(|ev| ev.id.as_str()),
        Some("planung")
    );
    assert_eq!(
        hub.active_stage().map(|stage| stage.event_id.as_str()),
        Some("planung")
    );
}

#[test]
fn empty_local_day_reports_an_empty_agenda() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("local noon");
    let tomorrow = now.date_naive() + Duration::days(1);
    let start = tomorrow
        .and_hms_opt(9, 0, 0)
        .expect("tomorrow morning")
        .and_local_timezone(Local)
        .single()
        .expect("tomorrow start");
    hub.cached_events.push(UnifiedEvent {
        id: "tomorrow".into(),
        title: "Morgen".into(),
        start_epoch_secs: start.timestamp(),
        end_epoch_secs: start.timestamp() + 3600,
        source_accounts: Vec::new(),
        ..UnifiedEvent::default()
    });

    assert!(hub.today_agenda(now).is_empty());
}

#[test]
fn ended_unified_event_stays_on_the_local_day_agenda() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 15, 0, 0)
        .single()
        .expect("now");
    let start = Local
        .with_ymd_and_hms(2026, 6, 15, 8, 0, 0)
        .single()
        .expect("start");
    let end = Local
        .with_ymd_and_hms(2026, 6, 15, 9, 0, 0)
        .single()
        .expect("end");
    hub.cached_events.push(UnifiedEvent {
        id: "past".into(),
        title: "Review".into(),
        start_epoch_secs: start.timestamp(),
        end_epoch_secs: end.timestamp(),
        ..UnifiedEvent::default()
    });

    let titles: Vec<String> = hub
        .today_agenda(now)
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Review".to_string()]);
}

#[test]
fn agenda_lists_only_the_local_day_in_the_active_context() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("personal".into()),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_context_filter(ContextFilter::Work);
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");

    push_timed(&mut hub, "arbeit", "Arbeit", (2026, 6, 15, 9, 0), "work");
    push_timed(
        &mut hub,
        "privat",
        "Privat",
        (2026, 6, 15, 10, 0),
        "personal",
    );
    push_timed(&mut hub, "morgen", "Morgen", (2026, 6, 16, 9, 0), "work");
    push_timed(&mut hub, "gestern", "Gestern", (2026, 6, 14, 9, 0), "work");
    hub.cached_events.push(UnifiedEvent {
        id: "block".into(),
        title: "Block".into(),
        all_day_date: Some("2026-06-15".into()),
        all_day_end_date: Some("2026-06-16".into()),
        source_accounts: vec![AccountId("work".into())],
        ..UnifiedEvent::default()
    });
    hub.cached_events.push(UnifiedEvent {
        id: "spanne".into(),
        title: "Spanne".into(),
        all_day_date: Some("2026-06-14".into()),
        all_day_end_date: Some("2026-06-16".into()),
        source_accounts: vec![AccountId("work".into())],
        ..UnifiedEvent::default()
    });
    hub.cached_events.push(UnifiedEvent {
        id: "frei".into(),
        title: "Frei".into(),
        all_day_date: Some("2026-06-14".into()),
        all_day_end_date: Some("2026-06-15".into()),
        source_accounts: vec![AccountId("work".into())],
        ..UnifiedEvent::default()
    });

    let mut titles: Vec<String> = hub
        .today_agenda(now)
        .into_iter()
        .map(|row| row.title)
        .collect();
    titles.sort();
    assert_eq!(
        titles,
        vec![
            "Arbeit".to_string(),
            "Block".to_string(),
            "Spanne".to_string()
        ]
    );
}

#[test]
fn agenda_orders_all_day_by_title_then_timed_by_start() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 16, 0, 0)
        .single()
        .expect("now");
    hub.cached_events
        .push(timed_event("mittag", "Mittag", 14, 0));
    hub.cached_events.push(all_day_event("zebra", "Zebra"));
    hub.cached_events
        .push(timed_event("zweite", "Zweite", 9, 0));
    hub.cached_events.push(all_day_event("alpha", "Alpha"));
    hub.cached_events.push(timed_event("erste", "Erste", 9, 0));

    let titles: Vec<String> = hub
        .today_agenda(now)
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(
        titles,
        vec![
            "Alpha".to_string(),
            "Zebra".to_string(),
            "Erste".to_string(),
            "Zweite".to_string(),
            "Mittag".to_string()
        ]
    );
}

#[test]
fn agenda_row_exposes_time_or_all_day_title_and_first_source_color() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![
            source("gold", "work", ContextKind::Work, "#F5C542"),
            source("teal", "work", ContextKind::Work, "#2DD4BF"),
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let mut planung = timed_event("planung", "Planung", 9, 0);
    planung.source_ids = vec!["teal".into(), "gold".into()];
    planung.source_accounts = vec![AccountId("work".into())];
    hub.cached_events.push(planung);
    let mut feiertag = all_day_event("feiertag", "Feiertag");
    feiertag.source_ids = vec!["gold".into()];
    feiertag.source_accounts = vec![AccountId("work".into())];
    hub.cached_events.push(feiertag);

    let agenda = hub.today_agenda(now);
    let planung = agenda
        .iter()
        .find(|row| row.title == "Planung")
        .expect("planung");
    assert_eq!(planung.time_label, "09:00–10:00");
    assert_eq!(planung.source_color_hex, "#2DD4BF");
    let feiertag = agenda
        .iter()
        .find(|row| row.title == "Feiertag")
        .expect("feiertag");
    assert_eq!(feiertag.time_label, "ganztägig 15.06.2026");
    assert_eq!(feiertag.source_color_hex, "#F5C542");
}

#[test]
fn later_now_on_the_next_local_date_replaces_the_agenda() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events
        .push(timed_on("montag", "Montag", 2026, 6, 15, 10, 0));
    hub.cached_events
        .push(timed_on("dienstag", "Dienstag", 2026, 6, 16, 10, 0));
    let monday = Local
        .with_ymd_and_hms(2026, 6, 15, 23, 30, 0)
        .single()
        .expect("monday");
    let tuesday = Local
        .with_ymd_and_hms(2026, 6, 16, 0, 30, 0)
        .single()
        .expect("tuesday");

    let monday_titles = titles_at(&hub, monday);
    let tuesday_titles = titles_at(&hub, tuesday);
    assert_eq!(monday_titles, vec!["Montag".to_string()]);
    assert_eq!(tuesday_titles, vec!["Dienstag".to_string()]);
}

#[test]
fn in_progress_unified_event_occupies_the_slot_ahead_of_a_later_one() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut standup = timed_event("standup", "Standup", 9, 0);
    standup.end_epoch_secs = standup.start_epoch_secs + 2 * 3600;
    standup.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    let mut review = timed_event("review", "Review", 14, 0);
    review.meeting_links = vec![join_link("https://meet.jit.si/review")];
    hub.cached_events.push(standup);
    hub.cached_events.push(review);

    assert_eq!(
        hub.today_slot(now),
        super::TodaySlot::Event {
            event_id: "standup".into(),
            title: "Standup".into(),
            time_label: "09:00–11:00".into(),
            relative_time_label: "Läuft · noch 1 Std.".into(),
            is_running: true,
            platform_label: Some("Jitsi"),
        }
    );
}

#[test]
fn earliest_later_unified_event_occupies_the_slot_after_an_earlier_one_ended() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let mut ended = timed_event("ended", "Review", 9, 0);
    ended.meeting_links = vec![join_link("https://meet.jit.si/ended")];
    let mut planung = timed_event("planung", "Planung", 14, 0);
    planung.meeting_links = vec![join_link("https://meet.jit.si/planung")];
    let mut spaeter = timed_event("spaeter", "Spaeter", 16, 0);
    spaeter.meeting_links = vec![join_link("https://meet.jit.si/spaeter")];
    hub.cached_events.push(spaeter);
    hub.cached_events.push(ended);
    hub.cached_events.push(planung);

    assert_eq!(
        hub.today_slot(now),
        super::TodaySlot::Event {
            event_id: "planung".into(),
            title: "Planung".into(),
            time_label: "14:00–15:00".into(),
            relative_time_label: "in 2 Std.".into(),
            is_running: false,
            platform_label: Some("Jitsi"),
        }
    );
}

#[test]
fn unified_event_without_a_join_target_does_not_occupy_the_slot() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut focus = timed_event("focus", "Fokus", 9, 0);
    focus.end_epoch_secs = focus.start_epoch_secs + 2 * 3600;
    let mut call = timed_event("call", "Call", 14, 0);
    call.meeting_links = vec![join_link("https://meet.jit.si/call")];
    hub.cached_events.push(focus);
    hub.cached_events.push(call);

    assert_eq!(
        hub.today_slot(now),
        super::TodaySlot::Event {
            event_id: "call".into(),
            title: "Call".into(),
            time_label: "14:00–15:00".into(),
            relative_time_label: "in 4 Std.".into(),
            is_running: false,
            platform_label: Some("Jitsi"),
        }
    );
}

#[test]
fn all_day_unified_event_does_not_occupy_the_slot() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 12, 0, 0)
        .single()
        .expect("now");
    let midnight = Local
        .with_ymd_and_hms(2026, 6, 15, 0, 0, 0)
        .single()
        .expect("midnight");
    hub.cached_events.push(UnifiedEvent {
        id: "block".into(),
        title: "Block".into(),
        start_epoch_secs: midnight.timestamp(),
        end_epoch_secs: midnight.timestamp() + 24 * 3600,
        all_day_date: Some("2026-06-15".into()),
        all_day_end_date: Some("2026-06-16".into()),
        meeting_links: vec![join_link("https://meet.jit.si/block")],
        ..UnifiedEvent::default()
    });
    let mut sync = timed_event("sync", "Sync", 15, 0);
    sync.meeting_links = vec![join_link("https://meet.jit.si/sync")];
    hub.cached_events.push(sync);

    assert_eq!(
        hub.today_slot(now),
        super::TodaySlot::Event {
            event_id: "sync".into(),
            title: "Sync".into(),
            time_label: "15:00–16:00".into(),
            relative_time_label: "in 3 Std.".into(),
            is_running: false,
            platform_label: Some("Jitsi"),
        }
    );
}

#[test]
fn slot_follows_the_active_context() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("work".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("personal".into()),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_context_filter(ContextFilter::Work);
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut personal = timed_event("privat", "Privat", 11, 0);
    personal.source_accounts = vec![AccountId("personal".into())];
    personal.meeting_links = vec![join_link("https://meet.jit.si/privat")];
    let mut work = timed_event("arbeit", "Arbeit", 15, 0);
    work.source_accounts = vec![AccountId("work".into())];
    work.meeting_links = vec![join_link("https://meet.jit.si/arbeit")];
    hub.cached_events.push(personal);
    hub.cached_events.push(work);

    assert_eq!(
        hub.today_slot(now),
        super::TodaySlot::Event {
            event_id: "arbeit".into(),
            title: "Arbeit".into(),
            time_label: "15:00–16:00".into(),
            relative_time_label: "in 5 Std.".into(),
            is_running: false,
            platform_label: Some("Jitsi"),
        }
    );
}

#[test]
fn slot_stays_empty_when_no_joinable_unified_event_remains_today() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 18, 0, 0)
        .single()
        .expect("now");
    let mut ended = timed_event("ended", "Review", 9, 0);
    ended.meeting_links = vec![join_link("https://meet.jit.si/ended")];
    let mut tomorrow = timed_on("morgen", "Morgen", 2026, 6, 16, 9, 0);
    tomorrow.meeting_links = vec![join_link("https://meet.jit.si/morgen")];
    hub.cached_events.push(ended);
    hub.cached_events.push(tomorrow);

    assert_eq!(hub.today_slot(now), super::TodaySlot::Empty);
}

#[test]
fn joining_the_slot_stays_on_today() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut call = timed_event("call", "Call", 11, 0);
    call.meeting_links = vec![join_link("https://meet.jit.si/call")];
    hub.cached_events.push(call);

    hub.join_today_slot(now).expect("join slot");

    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.active_stage().map(|stage| stage.event_id.as_str()),
        Some("call")
    );
}
