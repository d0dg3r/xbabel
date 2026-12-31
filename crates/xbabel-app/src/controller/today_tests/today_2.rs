use super::*;

#[test]
fn ringing_call_outside_the_context_occupies_the_slot_with_answer_and_reject() {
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
    let mut work = timed_event("arbeit", "Arbeit", 15, 0);
    work.source_accounts = vec![AccountId("work".into())];
    work.meeting_links = vec![join_link("https://meet.jit.si/arbeit")];
    hub.cached_events.push(work);

    hub.receive_incoming_call(&AccountId("personal".into()), 10);

    assert_eq!(
        hub.today_slot(now),
        super::TodaySlot::Call {
            account_id: AccountId("personal".into()),
            state: CallState::RingingIncoming,
            label: "Call eingehend · Privat".into(),
            actions: super::super::chats::CallActions {
                answer: true,
                reject: true,
                mute: false,
                hangup: false,
            },
            stage_line: None,
        }
    );
}

#[test]
fn dialing_call_occupies_the_slot_with_hangup() {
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
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut later = timed_event("spaeter", "Später", 15, 0);
    later.meeting_links = vec![join_link("https://meet.jit.si/spaeter")];
    hub.cached_events.push(later);
    hub.cached_conversations.push(direct_chat("ada", "work"));
    hub.note_live_session(AccountId("work".into()), 9222);
    hub.attach_call_provider(Box::new(ReportedCall {
        account_id: AccountId("work".into()),
        state: CallState::Dialing,
    }));

    hub.place_call("ada").expect("dial");

    assert_eq!(
        hub.today_slot(now),
        super::TodaySlot::Call {
            account_id: AccountId("work".into()),
            state: CallState::Dialing,
            label: "Call wählt · Arbeit".into(),
            actions: super::super::chats::CallActions {
                answer: false,
                reject: false,
                mute: false,
                hangup: true,
            },
            stage_line: None,
        }
    );
}

#[test]
fn connected_call_occupies_the_slot_with_mute_and_hangup() {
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
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut later = timed_event("spaeter", "Später", 15, 0);
    later.meeting_links = vec![join_link("https://meet.jit.si/spaeter")];
    hub.cached_events.push(later);
    hub.cached_conversations.push(direct_chat("ada", "work"));
    hub.note_live_session(AccountId("work".into()), 9222);
    hub.attach_call_provider(Box::new(ReportedCall {
        account_id: AccountId("work".into()),
        state: CallState::Connected,
    }));

    hub.place_call("ada").expect("connect");
    hub.set_section(HubSection::Today);

    assert_eq!(
        hub.today_slot(now),
        super::TodaySlot::Call {
            account_id: AccountId("work".into()),
            state: CallState::Connected,
            label: "Call verbunden · Arbeit".into(),
            actions: super::super::chats::CallActions {
                answer: false,
                reject: false,
                mute: true,
                hangup: true,
            },
            stage_line: None,
        }
    );
}

#[test]
fn meeting_stage_outside_the_context_occupies_the_slot_with_leave() {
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
    let mut personal = timed_event("privat", "Zahnarzt", 9, 0);
    personal.source_accounts = vec![AccountId("personal".into())];
    personal.meeting_links = vec![join_link("https://meet.jit.si/zahnarzt")];
    let mut work = timed_event("arbeit", "Arbeit", 15, 0);
    work.source_accounts = vec![AccountId("work".into())];
    work.meeting_links = vec![join_link("https://meet.jit.si/arbeit")];
    hub.cached_events.push(personal);
    hub.cached_events.push(work);

    hub.join_event_meeting("privat", now.timestamp())
        .expect("join stage");

    assert_eq!(
        hub.today_slot(now),
        super::TodaySlot::Stage(super::TodayStageLine {
            title: "Zahnarzt".into(),
            running: "läuft".into(),
            leave_label: "Verlassen".into(),
            platform_label: "Jitsi",
        })
    );
}

#[test]
fn call_owns_the_slot_and_keeps_the_meeting_stage_as_a_second_line() {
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
    let mut personal = timed_event("privat", "Zahnarzt", 9, 0);
    personal.source_accounts = vec![AccountId("personal".into())];
    personal.meeting_links = vec![join_link("https://meet.jit.si/zahnarzt")];
    let mut work = timed_event("arbeit", "Arbeit", 15, 0);
    work.source_accounts = vec![AccountId("work".into())];
    work.meeting_links = vec![join_link("https://meet.jit.si/arbeit")];
    hub.cached_events.push(personal);
    hub.cached_events.push(work);
    hub.join_event_meeting("privat", now.timestamp())
        .expect("join stage");
    hub.receive_incoming_call(&AccountId("personal".into()), 10);

    assert_eq!(
        hub.today_slot(now),
        super::TodaySlot::Call {
            account_id: AccountId("personal".into()),
            state: CallState::RingingIncoming,
            label: "Call eingehend · Privat".into(),
            actions: super::super::chats::CallActions {
                answer: true,
                reject: true,
                mute: false,
                hangup: false,
            },
            stage_line: Some(super::TodayStageLine {
                title: "Zahnarzt".into(),
                running: "läuft".into(),
                leave_label: "Verlassen".into(),
                platform_label: "Jitsi",
            }),
        }
    );
}

#[test]
fn ending_the_call_leaves_the_meeting_stage_in_the_slot() {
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
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut personal = timed_event("privat", "Zahnarzt", 9, 0);
    personal.source_accounts = vec![AccountId("personal".into())];
    personal.meeting_links = vec![join_link("https://meet.jit.si/zahnarzt")];
    let mut work = timed_event("arbeit", "Arbeit", 15, 0);
    work.source_accounts = vec![AccountId("work".into())];
    work.meeting_links = vec![join_link("https://meet.jit.si/arbeit")];
    hub.cached_events.push(personal);
    hub.cached_events.push(work);
    hub.join_event_meeting("privat", now.timestamp())
        .expect("join stage");
    hub.receive_incoming_call(&AccountId("personal".into()), 10);
    hub.attach_call_provider(Box::new(ReportedCall {
        account_id: AccountId("personal".into()),
        state: CallState::RingingIncoming,
    }));

    hub.hangup_call(&AccountId("personal".into()))
        .expect("end call");

    assert_eq!(
        hub.today_slot(now),
        super::TodaySlot::Stage(super::TodayStageLine {
            title: "Zahnarzt".into(),
            running: "läuft".into(),
            leave_label: "Verlassen".into(),
            platform_label: "Jitsi",
        })
    );
}

#[test]
fn ending_the_last_session_restores_the_next_unified_event() {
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
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut personal = timed_event("privat", "Zahnarzt", 9, 0);
    personal.source_accounts = vec![AccountId("personal".into())];
    personal.meeting_links = vec![join_link("https://meet.jit.si/zahnarzt")];
    let mut later = timed_event("spaeter", "Später", 15, 0);
    later.meeting_links = vec![join_link("https://meet.jit.si/spaeter")];
    hub.cached_events.push(personal);
    hub.cached_events.push(later);
    hub.join_event_meeting("privat", now.timestamp())
        .expect("join stage");

    hub.leave_stage().expect("leave stage");

    assert_eq!(
        hub.today_slot(now),
        super::TodaySlot::Event {
            event_id: "spaeter".into(),
            title: "Später".into(),
            time_label: "15:00–16:00".into(),
            relative_time_label: "in 5 Std.".into(),
            is_running: false,
            platform_label: Some("Jitsi"),
        }
    );
}

#[test]
fn activating_the_live_slot_does_not_join_a_meeting() {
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
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut later = timed_event("spaeter", "Später", 15, 0);
    later.meeting_links = vec![join_link("https://meet.jit.si/spaeter")];
    hub.cached_events.push(later);
    hub.receive_incoming_call(&AccountId("personal".into()), 10);

    let joined = hub.join_today_slot(now);

    assert!(joined.is_err());
    assert!(hub.active_stage().is_none());
    assert_eq!(hub.section(), HubSection::Today);
}

#[test]
fn today_omits_the_reminder_banner() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let event = UnifiedEvent {
        id: "ev-w".into(),
        title: "Standup".into(),
        start_epoch_secs: 20_000,
        end_epoch_secs: 21_800,
        meeting_links: vec![join_link("https://meet.jit.si/standup")],
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&event).expect("store event");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

    let due = hub.poll_reminders(19_800, 12);

    assert_eq!(due.len(), 1);
    assert_eq!(due[0].event_id, "ev-w");
    assert!(hub.reminder_banner().is_none());
}

#[test]
fn calendar_still_exposes_the_reminder_banner() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let event = UnifiedEvent {
        id: "ev-w".into(),
        title: "Standup".into(),
        start_epoch_secs: 20_000,
        end_epoch_secs: 21_800,
        meeting_links: vec![join_link("https://meet.jit.si/standup")],
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&event).expect("store event");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.poll_reminders(19_800, 12);
    hub.set_section(HubSection::Calendar);

    assert_eq!(
        hub.reminder_banner()
            .map(|reminder| reminder.event_id.as_str()),
        Some("ev-w")
    );
}

#[test]
fn today_omits_the_stage_bar() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut call = timed_event("call", "Standup", 11, 0);
    call.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(call);
    hub.join_event_meeting("call", now.timestamp())
        .expect("join stage");

    assert!(hub.active_stage().is_some());
    assert!(hub.stage_bar().is_none());
}

#[test]
fn today_omits_the_call_banner() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.receive_incoming_call(&AccountId("personal".into()), 10);

    assert!(hub.call_banner().is_some());
    assert!(hub.call_bar().is_none());
}

#[test]
fn calendar_still_exposes_the_call_banner() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.receive_incoming_call(&AccountId("personal".into()), 10);
    hub.set_section(HubSection::Calendar);

    assert!(hub.call_bar().is_some());
}

#[test]
fn calls_section_omits_active_call_banner_while_other_sections_show_it() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let account = AccountId("personal".into());
    hub.apply_call_event(
        account.clone(),
        xbabel_core::CallEvent::State(xbabel_core::CallState::Connected),
    );

    hub.set_section(HubSection::Chats);
    assert!(hub.call_bar().is_some());

    hub.set_section(HubSection::Calls);
    assert!(hub.call_banner().is_some());
    assert!(hub.call_bar().is_none());
}

#[test]
fn today_hides_calendar_view_controls() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

    assert!(!hub.shows_calendar_view_controls());
}

#[test]
fn calendar_shows_calendar_view_controls() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Calendar);

    assert!(hub.shows_calendar_view_controls());
}

#[test]
fn today_hides_event_babelfish_actions() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_babelfish_enabled(true).expect("enable babelfish");

    assert!(!hub.event_babelfish_actions_visible());
}

#[test]
fn calendar_shows_event_babelfish_actions_when_enabled() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Calendar);
    hub.set_babelfish_enabled(true).expect("enable babelfish");

    assert!(hub.event_babelfish_actions_visible());
}

#[test]
fn open_window_refreshes_today_when_the_local_day_changes() {
    let noted = NaiveDate::from_ymd_opt(2026, 6, 15).expect("noted day");
    let same_evening = Local
        .with_ymd_and_hms(2026, 6, 15, 23, 59, 30)
        .single()
        .expect("same evening");
    let after_midnight = Local
        .with_ymd_and_hms(2026, 6, 16, 0, 0, 1)
        .single()
        .expect("after midnight");

    assert!(!local_day_changed(noted, same_evening));
    assert!(local_day_changed(noted, after_midnight));
}

#[test]
fn calendar_still_exposes_the_stage_bar() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut call = timed_event("call", "Standup", 11, 0);
    call.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(call);
    hub.join_event_meeting("call", now.timestamp())
        .expect("join stage");
    hub.set_section(HubSection::Calendar);

    assert_eq!(
        hub.stage_bar().map(|stage| stage.event_id.as_str()),
        Some("call")
    );
}

#[test]
fn palette_join_next_meeting_joins_a_later_day_and_switches_to_calendar() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 18, 0, 0)
        .single()
        .expect("now");
    let mut tomorrow = timed_on("morgen", "Morgen", 2026, 6, 16, 9, 0);
    tomorrow.meeting_links = vec![join_link("https://meet.jit.si/morgen")];
    hub.cached_events.push(tomorrow);

    let join_cmd = PaletteItem::Command {
        id: "cmd-join-next",
        label: "Nächstes Meeting beitreten",
        hint: "Smart-Join",
        action: QuickCommand::JoinNextMeeting,
    };
    assert_eq!(
        hub.execute_palette_item(&join_cmd, now.timestamp())
            .expect("join next"),
        PaletteOutcome::JoinedMeeting("morgen".into())
    );
    assert_eq!(hub.section(), HubSection::Calendar);
}

#[test]
fn english_meeting_stage_on_today_offers_leave() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut event = timed_event("meet", "Standup", 9, 0);
    event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(event);
    hub.join_event_meeting("meet", now.timestamp())
        .expect("join stage");
    let super::TodaySlot::Stage(line) = hub.today_slot(now) else {
        panic!("MeetingStage slot");
    };
    assert_eq!(line.leave_label, "Leave");
}

#[test]
fn english_meeting_stage_on_today_says_it_is_running() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut event = timed_event("meet", "Standup", 9, 0);
    event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(event);
    hub.join_event_meeting("meet", now.timestamp())
        .expect("join stage");
    let super::TodaySlot::Stage(line) = hub.today_slot(now) else {
        panic!("MeetingStage slot");
    };
    assert_eq!(line.running, "running");
}

#[test]
fn english_unmuted_meeting_stage_offers_mute() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut event = timed_event("meet", "Standup", 9, 0);
    event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(event);
    hub.join_event_meeting("meet", now.timestamp())
        .expect("join stage");
    assert_eq!(hub.meeting_stage_mute_label(), "Mute");
}

#[test]
fn german_unmuted_meeting_stage_offers_stumm() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut event = timed_event("meet", "Standup", 9, 0);
    event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(event);
    hub.join_event_meeting("meet", now.timestamp())
        .expect("join stage");
    assert_eq!(hub.meeting_stage_mute_label(), "Stumm");
}

#[test]
fn english_muted_meeting_stage_offers_unmute() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut event = timed_event("meet", "Standup", 9, 0);
    event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(event);
    hub.join_event_meeting("meet", now.timestamp())
        .expect("join stage");
    hub.toggle_stage_mute().expect("mute");
    assert_eq!(hub.meeting_stage_mute_label(), "Unmute");
}

#[test]
fn german_muted_meeting_stage_offers_ton_an() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut event = timed_event("meet", "Standup", 9, 0);
    event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(event);
    hub.join_event_meeting("meet", now.timestamp())
        .expect("join stage");
    hub.toggle_stage_mute().expect("mute");
    assert_eq!(hub.meeting_stage_mute_label(), "Ton an");
}

#[test]
fn english_meeting_stage_names_an_incoming_call() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.meeting_stage_incoming_call_label(), "Incoming Call");
}

#[test]
fn german_meeting_stage_keeps_the_call_name() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(hub.meeting_stage_incoming_call_label(), "Eingehender Call");
}

#[test]
fn german_meeting_stage_live_badge_stays_live() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(hub.meeting_stage_live_label(), "LIVE");
}

#[test]
fn english_stage_join_without_a_link_names_the_missing_link() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let event = timed_event("meet", "Standup", 9, 0);
    hub.cached_events.push(event);
    let err = hub
        .join_event_meeting("meet", 1_700_000_000)
        .expect_err("no link");
    assert_eq!(err.message, "Event has no recognized meeting link");
}

#[test]
fn english_missing_event_names_the_missing_event() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let err = hub
        .join_event_meeting("missing", 1_700_000_000)
        .expect_err("missing");
    assert_eq!(err.message, "Event 'missing' was not found");
}

#[test]
fn meeting_stage_mute_status_stays_the_device_token() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let mut event = timed_event("meet", "Standup", 9, 0);
    event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(event);
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    hub.join_event_meeting("meet", now.timestamp())
        .expect("join stage");
    assert_eq!(hub.toggle_stage_mute().expect("mute"), "noop");
    hub.set_interface_language(InterfaceLanguage::German)
        .expect("save language");
    assert_eq!(hub.toggle_stage_mute().expect("unmute"), "noop");
}

#[test]
fn today_drafts_preview_lists_pending_drafts_and_jumps_to_drafts_section() {
    use xbabel_core::{DraftProposal, DraftProposalKind};
    use xbabel_store::DraftStore;

    let mut store = SqliteHubStore::open_in_memory().expect("store");
    let empty_hub = HubController::boot(
        HubConfig::default(),
        Box::new(SqliteHubStore::open_in_memory().expect("empty store")),
    )
    .expect("boot");
    assert_eq!(empty_hub.today_drafts_preview(), None);

    store
        .create_draft(&DraftProposal {
            id: "draft-today-1".into(),
            kind: DraftProposalKind::ChatReply,
            context_id: ContextKind::Work,
            account_id: AccountId("teams:org:1".into()),
            conversation_id: Some("19:mara".into()),
            body: "Passt, ich schaue mir den PR gleich an.".into(),
            event_id: None,
            title: None,
            start_epoch_secs: None,
            end_epoch_secs: None,
            description: None,
            location: None,
        })
        .expect("create draft");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let preview = hub.today_drafts_preview().expect("today drafts preview");
    assert_eq!(preview.total_count, 1);
    assert_eq!(preview.heading, "Babelfish Entwürfe");
    assert_eq!(preview.open_label, "Entwürfe öffnen");
    assert_eq!(preview.items.len(), 1);
    assert_eq!(preview.items[0].draft_id, "draft-today-1");
    assert_eq!(
        preview.items[0].summary,
        "Passt, ich schaue mir den PR gleich an."
    );

    hub.set_context_filter(ContextFilter::Personal);
    assert_eq!(hub.today_drafts_preview(), None);

    hub.set_context_filter(ContextFilter::Work);
    hub.set_section(HubSection::Today);
    assert!(hub.switch_section_by_shortcut("8", false));
    assert_eq!(hub.section(), HubSection::Drafts);
}

#[test]
fn german_today_header_formats_date_counts_and_quick_action() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 12, 6, 9, 0, 0)
        .single()
        .expect("now");
    hub.cached_events
        .push(timed_on("standup", "Standup", 2026, 12, 6, 9, 30));
    hub.cached_events
        .push(timed_on("review", "Review", 2026, 12, 6, 14, 0));
    hub.cached_events
        .push(timed_on("tomorrow", "Morgen", 2026, 12, 7, 10, 0));
    hub.cached_conversations.push(ConversationSummary {
        id: "chat-1".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Mara".into(),
        unread_count: 2,
        latest_line: "Hallo".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.cached_conversations.push(ConversationSummary {
        id: "chat-2".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Group,
        title: "Team".into(),
        unread_count: 3,
        latest_line: "Update".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });

    let header = hub.today_header(now);
    assert_eq!(header.title, "Heute");
    assert_eq!(header.date_label, "Sonntag, 6. Dezember");
    assert_eq!(header.agenda_count, 2);
    assert_eq!(header.unread_total, 2);
    assert_eq!(header.agenda_summary, "2 Termine");
    assert_eq!(header.unread_summary, "2 ungelesen");
    assert_eq!(header.new_event_label, "+ Termin");
}

#[test]
fn english_today_header_formats_date_counts_and_quick_action() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let now = Local
        .with_ymd_and_hms(2026, 12, 6, 9, 0, 0)
        .single()
        .expect("now");
    hub.cached_events
        .push(timed_on("standup", "Standup", 2026, 12, 6, 9, 30));
    hub.cached_conversations.push(ConversationSummary {
        id: "chat-1".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Mara".into(),
        unread_count: 1,
        latest_line: "Hello".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });

    let header = hub.today_header(now);
    assert_eq!(header.title, "Today");
    assert_eq!(header.date_label, "Sunday, December 6");
    assert_eq!(header.agenda_count, 1);
    assert_eq!(header.unread_total, 1);
    assert_eq!(header.agenda_summary, "1 event");
    assert_eq!(header.unread_summary, "1 unread");
    assert_eq!(header.new_event_label, "+ Event");
}

#[test]
fn today_slot_formats_upcoming_event_countdown_in_german() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 5, 0)
        .single()
        .expect("now");
    let mut standup = timed_event("standup", "Standup", 10, 30);
    standup.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(standup);

    match hub.today_slot(now) {
        super::TodaySlot::Event {
            relative_time_label,
            is_running,
            platform_label,
            ..
        } => {
            assert_eq!(relative_time_label, "in 25 Min.");
            assert!(!is_running);
            assert_eq!(platform_label, Some("Jitsi"));
        }
        other => panic!("expected event slot, got {other:?}"),
    }
}

#[test]
fn today_slot_formats_running_event_remaining_time_in_german() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 15, 0)
        .single()
        .expect("now");
    let mut standup = timed_event("standup", "Standup", 10, 0);
    standup.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(standup);

    match hub.today_slot(now) {
        super::TodaySlot::Event {
            relative_time_label,
            is_running,
            ..
        } => {
            assert_eq!(relative_time_label, "Läuft · noch 45 Min.");
            assert!(is_running);
        }
        other => panic!("expected running event slot, got {other:?}"),
    }
}

#[test]
fn today_slot_formats_upcoming_event_in_hours_and_minutes_in_english() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 9, 10, 0)
        .single()
        .expect("now");
    let mut review = timed_event("review", "Review", 10, 30);
    review.meeting_links = vec![join_link("https://meet.jit.si/review")];
    hub.cached_events.push(review);

    match hub.today_slot(now) {
        super::TodaySlot::Event {
            relative_time_label,
            is_running,
            ..
        } => {
            assert_eq!(relative_time_label, "in 1 h 20 min");
            assert!(!is_running);
        }
        other => panic!("expected upcoming event slot, got {other:?}"),
    }
}

#[test]
fn today_slot_formats_running_event_under_one_minute_in_english() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 59, 30)
        .single()
        .expect("now");
    let mut standup = timed_event("standup", "Standup", 10, 0);
    standup.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(standup);

    match hub.today_slot(now) {
        super::TodaySlot::Event {
            relative_time_label,
            is_running,
            ..
        } => {
            assert_eq!(relative_time_label, "Running · < 1 min left");
            assert!(is_running);
        }
        other => panic!("expected running event slot, got {other:?}"),
    }
}
