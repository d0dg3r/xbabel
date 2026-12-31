use super::*;

#[test]
fn live_refresh_replaces_the_inbox_and_keeps_presence_when_the_session_is_down() {
    use xbabel_core::{ChatLine, ConversationKind, PresenceStatus, SessionHealth};

    let mut config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("teams:personal:2".into()),
                display_name: "Personal".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let specs = {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config.clone(), Box::new(store)).expect("boot");
        hub.teams_session_specs()
    };
    assert_eq!(specs.len(), 2);
    assert_eq!(specs[0].entry_url(), "https://teams.cloud.microsoft/");
    assert_eq!(specs[1].entry_url(), "https://teams.live.com/v2/");

    config.work_quiet_hours.enabled = true;
    config.work_quiet_hours.active_start_hour = 8;
    config.work_quiet_hours.active_end_hour = 18;
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&chat_summary(
            "old",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Old",
            1,
            "cached",
        ))
        .unwrap();
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Offline,
        conversations: Err("cdp down".into()),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    assert_eq!(hub.visible_conversations()[0].title, "Old");
    assert_eq!(hub.chat_error(), Some("cdp down"));
    assert_eq!(
        hub.account_presence(&AccountId("teams:org:1".into())),
        Some(PresenceStatus::Away)
    );

    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![
            chat_summary(
                "ada",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Direct,
                "Ada",
                2,
                "hi",
            ),
            chat_summary(
                "chan",
                "teams:org:1",
                ContextKind::Work,
                ConversationKind::Channel,
                "General",
                9,
                "nope",
            ),
        ]),
        messages: Ok(vec![ChatLine {
            root_id: None,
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
    })));
    hub.attach_presence_provider(Box::new(FakePresence {
        account_id: AccountId("teams:org:1".into()),
        status: PresenceStatus::Available,
    }));
    hub.refresh_live_inbox();
    let titles: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|chat| chat.title.as_str())
        .collect();
    assert_eq!(titles, vec!["Ada"]);
    assert_eq!(
        hub.account_presence(&AccountId("teams:org:1".into())),
        Some(PresenceStatus::Available)
    );
    assert!(hub.chat_error().is_none());

    hub.open_conversation("ada").expect("open");
    hub.settle_open_history();
    assert_eq!(hub.open_thread().unwrap().lines[0].body, "latest page");
    assert_eq!(hub.visible_conversations()[0].unread_count, 0);

    let alert = hub.note_new_message("ada", 22);
    assert!(alert.badge);
    assert!(!alert.sound);
    assert!(!alert.desktop);
    assert_eq!(hub.visible_conversations()[0].unread_count, 1);

    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(Vec::new()),
        messages: Ok(Vec::new()),
        send_error: Some("send failed".into()),
    })));
    hub.send_conversation_text("ada", "hello")
        .expect("send starts");
    hub.poll_chat_actions();
    let refused = hub.open_thread().unwrap().lines.last().unwrap().id.clone();
    assert!(hub.pending_message_offers_retry(&refused));
    assert_eq!(hub.visible_conversations()[0].title, "Ada");
}

#[test]
fn an_empty_page_keeps_the_open_inbox_and_a_sent_line() {
    use xbabel_core::{ChatLine, ConversationKind, SessionHealth};

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:personal:2".into()),
        health: SessionHealth::Connected,
        conversations: Ok(Vec::new()),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            1,
            "hi",
        )]),
        messages: Ok(vec![ChatLine {
            root_id: None,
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
    })));
    hub.refresh_live_inbox();
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada"]
    );
    assert!(hub.chat_error().is_none());

    hub.open_conversation("ada").expect("open");
    hub.settle_open_history();
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(Vec::new()),
        messages: Ok(Vec::new()),
        send_error: None,
    })));
    hub.refresh_live_inbox();
    assert_eq!(hub.visible_conversations()[0].title, "Ada");
    assert_eq!(hub.open_thread().unwrap().lines[0].body, "latest page");
    hub.send_conversation_text("ada", "ping").expect("send");
    hub.poll_chat_actions();
    assert_eq!(
        hub.open_thread().unwrap().lines.last().unwrap().body,
        "ping"
    );
    hub.close_thread();
    assert!(hub.open_thread().is_none());
    assert_eq!(hub.visible_conversations()[0].title, "Ada");
}

#[test]
fn work_and_personal_unified_events_pick_matching_teams_accounts() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::MeetingPlatform;
    use xbabel_store::InMemorySecretStore;
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let store = SqliteHubStore::open_in_memory().expect("store");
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
                AccountConfig {
                    id: AccountId("teams:org:1".into()),
                    display_name: "Work".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: AccountId("teams:personal:2".into()),
                    display_name: "Personal".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        },
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(FakeStage {
            opened: std::rc::Rc::clone(&opened),
            muted: std::rc::Rc::new(std::cell::RefCell::new(false)),
            closed: std::rc::Rc::new(std::cell::RefCell::new(0)),
        }),
    )
    .expect("boot");
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        AccountId("teams:org:1".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    let org_url = "https://teams.microsoft.com/l/meetup-join/org-room";
    let pers_url = "https://teams.live.com/meet/pers-room";
    hub.cached_events.extend([
        UnifiedEvent {
            id: "work-cal-meet".into(),
            title: "Work Townhall".into(),
            start_epoch_secs: 10,
            end_epoch_secs: 20,
            source_accounts: vec![AccountId("cal:work".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: org_url.into(),
            }],
            ..UnifiedEvent::default()
        },
        UnifiedEvent {
            id: "pers-cal-meet".into(),
            title: "Family".into(),
            start_epoch_secs: 30,
            end_epoch_secs: 40,
            source_accounts: vec![AccountId("cal:pers".into())],
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Teams,
                url: pers_url.into(),
            }],
            ..UnifiedEvent::default()
        },
    ]);

    hub.join_event_meeting("work-cal-meet", 11)
        .expect("Work UnifiedEvent → Org Call");
    assert_eq!(
        hub.call_banner().map(|banner| banner.account_id.0.as_str()),
        Some("teams:org:1")
    );
    assert!(hub.active_stage().is_none());
    assert_eq!(
        log.borrow().as_slice(),
        &[
            format!("join:{org_url}"),
            "refresh_devices".to_string(),
            "list_cameras".to_string(),
            "select_input:default".to_string(),
            "select_output:default".to_string(),
            "select_camera:default".to_string(),
            "set_mic_settings:auto:false".to_string(),
        ]
    );

    hub.hangup_call(&AccountId("teams:org:1".into()))
        .expect("hangup Org Call");
    hub.join_event_meeting("pers-cal-meet", 31)
        .expect("Personal UnifiedEvent → Personal MeetingStage");
    assert!(hub.call_banner().is_none());
    assert_eq!(
        hub.active_stage().map(|stage| stage.account_id.0.as_str()),
        Some("teams:personal:2")
    );
    assert_eq!(
        opened.borrow().as_slice(),
        &[(
            AccountId("teams:personal:2".into()),
            ContextKind::Personal,
            pers_url.to_string()
        )]
    );
}

#[test]
fn failed_busy_accept_keeps_state_consistent_and_shows_the_error() {
    use xbabel_core::{IncomingCallOffer, Participant};

    let account = AccountId("teams:org:1".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(two_teams_config(), Box::new(store)).expect("boot");
    hub.attach_call_provider(Box::new(AnswerFailsCall {
        account_id: account.clone(),
    }));
    hub.apply_call_event(
        account.clone(),
        xbabel_core::CallEvent::State(CallState::Connected),
    );
    hub.set_active_call_conversation(Some("old".into()));
    assert!(hub.blocks_teams_join(&account));
    let offer = IncomingCallOffer {
        ring_id: 7,
        caller: Participant {
            id: "ada".into(),
            display_name: "Ada".into(),
            email: None,
        },
        conversation_id: Some("new".into()),
        video: false,
        is_group: false,
        subject: None,
    };
    hub.receive_incoming_call_offer(&account, offer, 12);

    let err = hub
        .answer_call_with_media(&account, xbabel_core::CallStartMedia::Audio)
        .expect_err("answer fails");

    assert_eq!(err.message, "ring gone");
    assert!(!hub.blocks_teams_join(&account), "active call was hung up");
    assert_eq!(hub.active_call_conversation_id(), None);
    assert!(
        hub.incoming_call_banner().is_some(),
        "offer stays answerable"
    );
    assert_eq!(hub.chat_error(), Some("ring gone"));
}

#[test]
fn ring_ended_with_other_ring_id_keeps_the_current_offer() {
    use xbabel_core::{CallEndKind, CallEvent, IncomingCallOffer, Participant};

    let account = AccountId("teams:org:1".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(two_teams_config(), Box::new(store)).expect("boot");
    let offer = IncomingCallOffer {
        ring_id: 7,
        caller: Participant {
            id: "ada".into(),
            display_name: "Ada".into(),
            email: None,
        },
        conversation_id: None,
        video: false,
        is_group: false,
        subject: None,
    };
    hub.receive_incoming_call_offer(&account, offer, 12);

    hub.apply_call_event(
        account.clone(),
        CallEvent::RingEnded {
            ring_id: 8,
            kind: CallEndKind::Cancelled,
            answered_by: None,
        },
    );
    assert!(
        hub.incoming_call_banner().is_some(),
        "other ring must not clear"
    );

    hub.apply_call_event(
        account,
        CallEvent::RingEnded {
            ring_id: 7,
            kind: CallEndKind::Cancelled,
            answered_by: None,
        },
    );
    assert!(hub.incoming_call_banner().is_none());
    assert!(hub.call_banner().is_none());
}

#[test]
fn teams_join_reuses_the_live_session_and_leave_returns_the_client() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{ConversationKind, MeetingPlatform, SessionHealth};

    let reused = Rc::new(RefCell::new(Vec::new()));
    let returned = Rc::new(RefCell::new(Vec::new()));
    let spawned = Rc::new(RefCell::new(Vec::new()));
    let lock = std::sync::Arc::new(std::sync::Mutex::new(
        xbabel_core::ChromiumProfileLock::default(),
    ));
    let partition = stage_partition_name(&AccountId("teams:org:1".into()), ContextKind::Work);
    lock.lock()
        .unwrap_or_else(|err| err.into_inner())
        .try_acquire(&partition)
        .expect("session holds the partition");

    let store = SqliteHubStore::open_in_memory().expect("store");
    let stage = ReuseStage {
        lock: std::sync::Arc::clone(&lock),
        partition,
        reused: Rc::clone(&reused),
        returned: Rc::clone(&returned),
        spawned: Rc::clone(&spawned),
    };
    let mut hub = HubController::boot_with_stage(
        two_teams_config(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(stage),
    )
    .expect("boot");
    hub.note_live_session(AccountId("teams:org:1".into()), 9333);
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "ada",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Ada",
            0,
            "hi",
        )]),
        messages: Ok(vec![ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "m".into(),
            body: "page".into(),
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
    hub.cached_events.push(UnifiedEvent {
        id: "meet".into(),
        title: "Teams".into(),
        start_epoch_secs: 10,
        end_epoch_secs: 20,
        source_accounts: vec![AccountId("teams:org:1".into())],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Teams,
            url: "https://teams.microsoft.com/l/meetup-join/abc".into(),
        }],
        ..UnifiedEvent::default()
    });

    hub.join_event_meeting("meet", 11).expect("reuse");
    assert_eq!(
        reused.borrow().as_slice(),
        [(
            9333_u16,
            "https://teams.microsoft.com/l/meetup-join/abc".to_string()
        )]
    );
    assert!(spawned.borrow().is_empty());
    assert!(hub.send_conversation_text("ada", "wait").is_err());
    hub.leave_stage().expect("return");
    assert_eq!(
        returned.borrow().as_slice(),
        ["https://teams.cloud.microsoft/"]
    );
    assert!(
        lock.lock()
            .unwrap_or_else(|err| err.into_inner())
            .try_acquire(&stage_partition_name(
                &AccountId("teams:org:1".into()),
                ContextKind::Work
            ))
            .is_err(),
        "the live session still owns the partition"
    );
    hub.open_conversation("ada").expect("client again");
}

#[test]
fn provider_errors_stay_visible_and_a_down_session_keeps_each_presence() {
    use xbabel_core::{ConversationKind, SessionHealth};

    let mut config = two_teams_config();
    config.work_quiet_hours.enabled = true;
    config.work_quiet_hours.active_start_hour = 8;
    config.work_quiet_hours.active_end_hour = 18;
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&ConversationSummary {
            id: "ada".into(),
            account_id: AccountId("teams:org:1".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 1,
            latest_line: "cached".into(),
            latest_from_self: false,
            presence: Some(PresenceStatus::Busy),
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .unwrap();
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.note_live_session(AccountId("teams:org:1".into()), 9333);
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Err("cdp down".into()),
        messages: Err("thread down".into()),
        send_error: None,
    })));
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:personal:2".into()),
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
    assert_eq!(hub.chat_error(), Some("cdp down"));
    assert_eq!(hub.visible_conversations()[0].title, "Ada");
    let _ = hub.open_conversation("ada");
    hub.settle_open_history();
    assert_eq!(
        hub.open_history_mark(),
        Some(crate::controller::chats::HistoryMark::CouldNotLoad)
    );

    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![
            ConversationSummary {
                id: "ada".into(),
                account_id: AccountId("teams:org:1".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 4,
                latest_line: "live".into(),
                latest_from_self: false,
                presence: Some(PresenceStatus::Busy),
                direct_participant_email: None,
                direct_participant_id: None,
            },
            ConversationSummary {
                id: "bob".into(),
                account_id: AccountId("teams:org:1".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Bob".into(),
                unread_count: 0,
                latest_line: "there".into(),
                latest_from_self: false,
                presence: Some(PresenceStatus::Available),
                direct_participant_email: None,
                direct_participant_id: None,
            },
        ]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.attach_presence_provider(Box::new(FakePresence {
        account_id: AccountId("teams:org:1".into()),
        status: PresenceStatus::Away,
    }));
    hub.refresh_live_inbox_at(22);
    let ada = hub
        .visible_conversations()
        .iter()
        .copied()
        .find(|chat| chat.id == "ada")
        .expect("ada");
    let bob = hub
        .visible_conversations()
        .iter()
        .copied()
        .find(|chat| chat.id == "bob")
        .expect("bob");
    assert_eq!(ada.presence, Some(PresenceStatus::Busy));
    assert_eq!(bob.presence, Some(PresenceStatus::Available));
    assert_eq!(
        hub.account_presence(&AccountId("teams:org:1".into())),
        Some(PresenceStatus::Away)
    );
    let alerts = hub.take_message_alerts();
    assert_eq!(alerts.len(), 1);
    assert!(alerts[0].badge);
    assert!(!alerts[0].sound && !alerts[0].desktop);

    hub.observe_session_health(&AccountId("teams:org:1".into()), SessionHealth::Offline);
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams:org:1".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "gone",
            "teams:org:1",
            ContextKind::Work,
            ConversationKind::Direct,
            "Gone",
            0,
            "wiped",
        )]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    assert!(
        hub.visible_conversations()
            .iter()
            .any(|chat| chat.id == "ada")
    );
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .find(|chat| chat.id == "ada")
            .and_then(|chat| chat.presence),
        Some(PresenceStatus::Busy)
    );
}

#[test]
fn surfaces_sync_error_without_dropping_cached_events() {
    use xbabel_store::InMemorySecretStore;

    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "cached-1".into(),
            title: "Cached Meeting".into(),
            start_epoch_secs: 1_700_000_000,
            end_epoch_secs: 1_700_003_600,
            source_accounts: vec![AccountId("acc-1".into())],
            source_ids: vec!["src-1".into()],
            ..UnifiedEvent::default()
        })
        .expect("seed cached event");

    let mut hub = HubController::boot_with_secrets(
        HubConfig {
            calendar_sources: vec![CalendarSourceConfig {
                id: "src-1".into(),
                account_id: AccountId("acc-1".into()),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Work,
                name: "Unreachable ICS".into(),
                color_hex: "#EF4444".into(),
                enabled: true,
                writable: false,
                url: "http://127.0.0.1:9/dead.ics".into(),
                username: None,
            }],
            ..HubConfig::default()
        },
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");

    let report = hub.sync_now(1_700_000_000).expect("sync returns report");
    assert_eq!(report.errors.len(), 1);
    assert_eq!(hub.last_sync_errors().len(), 1);
    assert_eq!(hub.visible_events().len(), 1);
    assert_eq!(hub.visible_events()[0].title, "Cached Meeting");
}

#[test]
fn navigates_anchor_date_and_filters_events_per_view() {
    use chrono::{NaiveDate, TimeZone, Utc};

    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let day1 = Utc
        .with_ymd_and_hms(2026, 12, 1, 9, 0, 0)
        .unwrap()
        .timestamp();
    let day5 = Utc
        .with_ymd_and_hms(2026, 12, 5, 11, 0, 0)
        .unwrap()
        .timestamp();
    let next_month = Utc
        .with_ymd_and_hms(2027, 1, 10, 14, 0, 0)
        .unwrap()
        .timestamp();

    for (id, title, start) in [
        ("d1", "Day 1", day1),
        ("d5", "Day 5", day5),
        ("m2", "Next Month", next_month),
    ] {
        store
            .upsert_unified_event(&UnifiedEvent {
                id: id.into(),
                title: title.into(),
                start_epoch_secs: start,
                end_epoch_secs: start + 3600,
                ..UnifiedEvent::default()
            })
            .expect("seed");
    }

    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());

    hub.set_calendar_view(CalendarView::Day);
    assert_eq!(hub.events_for_active_view().len(), 1);
    assert_eq!(hub.events_for_active_view()[0].id, "d1");

    hub.set_calendar_view(CalendarView::Week);
    assert_eq!(hub.events_for_active_view().len(), 2);

    hub.set_calendar_view(CalendarView::Month);
    assert_eq!(hub.events_for_active_view().len(), 2);

    hub.step_period(1);
    assert_eq!(
        hub.anchor_date(),
        NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()
    );
    assert_eq!(hub.events_for_active_view().len(), 1);
    assert_eq!(hub.events_for_active_view()[0].id, "m2");

    hub.set_calendar_view(CalendarView::Agenda);
    hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());
    assert_eq!(hub.events_for_active_view().len(), 3);
}

#[test]
fn rsvp_and_conflict_lookup_work_through_hub_controller() {
    use xbabel_core::RsvpStatus;

    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let a = UnifiedEvent {
        id: "ev-a".into(),
        title: "Call A".into(),
        start_epoch_secs: 9 * 3600,
        end_epoch_secs: 10 * 3600,
        read_only: false,
        ..UnifiedEvent::default()
    };
    let b = UnifiedEvent {
        id: "ev-b".into(),
        title: "Call B".into(),
        start_epoch_secs: 9 * 3600 + 1800,
        end_epoch_secs: 10 * 3600 + 1800,
        read_only: false,
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&a).expect("seed a");
    store.upsert_unified_event(&b).expect("seed b");

    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_event("ev-a");

    let conflicts = hub.selected_event_conflicts();
    assert_eq!(conflicts.len(), 1);
    assert_eq!(conflicts[0].id, "ev-b");

    hub.rsvp_selected_event(RsvpStatus::Accepted)
        .expect("rsvp accepted");
    assert_eq!(
        hub.selected_event().and_then(|e| e.rsvp_status),
        Some(RsvpStatus::Accepted)
    );
}

#[test]
fn polls_pre_join_reminders_respecting_work_quiet_hours() {
    let mut config = HubConfig {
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
    config.work_quiet_hours.enabled = true;
    config.work_quiet_hours.active_start_hour = 8;
    config.work_quiet_hours.active_end_hour = 18;

    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let work_ev = UnifiedEvent {
        id: "ev-w".into(),
        title: "Work Standup".into(),
        start_epoch_secs: 20_000,
        end_epoch_secs: 21_800,
        source_accounts: vec![AccountId("work-cal".into())],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/work-standup".into(),
        }],
        ..UnifiedEvent::default()
    };
    let pers_ev = UnifiedEvent {
        id: "ev-p".into(),
        title: "Dentist Call".into(),
        start_epoch_secs: 20_000,
        end_epoch_secs: 21_800,
        source_accounts: vec![AccountId("pers-cal".into())],
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&work_ev).unwrap();
    store.upsert_unified_event(&pers_ev).unwrap();

    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

    // At 21:00 only Personal reminder triggers; Work stays silent.
    let due_evening = hub.poll_reminders(19_800, 21);
    assert_eq!(due_evening.len(), 1);
    assert_eq!(due_evening[0].event_id, "ev-p");
    assert_eq!(
        hub.active_reminder().map(|r| r.event_id.as_str()),
        Some("ev-p")
    );

    hub.dismiss_reminder("ev-p");
    assert!(hub.active_reminder().is_none());

    // At 09:00 Work reminder triggers cleanly.
    let due_morning = hub.poll_reminders(19_800, 9);
    assert_eq!(due_morning.len(), 1);
    assert_eq!(due_morning[0].event_id, "ev-w");
}

#[test]
fn adds_google_sources_storing_refresh_token_only_in_secret_store_and_creates_meet_event() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret, google_secret_key};

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock gcal server");
    let port = listener.local_addr().unwrap().port();
    let base_url = format!("http://127.0.0.1:{port}");

    let srv = thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap();
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let first_line = req.lines().next().unwrap_or("");

            let body = if first_line.contains("/token") {
                serde_json::json!({
                    "access_token": "ya29.mock-access",
                    "expires_in": 3600,
                    "token_type": "Bearer"
                })
                .to_string()
            } else {
                serde_json::json!({
                    "id": "g-ev-ctrl-1",
                    "hangoutLink": "https://meet.google.com/ctrl-meet-xyz"
                })
                .to_string()
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(resp.as_bytes()).unwrap();
        }
    });

    let dir = tempfile::tempdir().expect("tempdir");
    let config_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(config_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");

    let oauth_secret = GoogleOAuthSecret {
        client_id: "gcal-client-id".into(),
        client_secret: Some("super-secret-client-secret".into()),
        refresh_token: "1//super-secret-refresh-token".into(),
        token_endpoint: Some(format!("{base_url}/token")),
        granted_at_epoch_secs: None,
        scopes: Vec::new(),
    };
    let discovered = vec![GoogleCalendarInfo {
        id: "primary".into(),
        summary: "Google Arbeit".into(),
        primary: true,
        writable: true,
        background_color: Some("#4285F4".into()),
    }];

    let added = hub
        .add_google_calendar_sources(
            "Google Work".into(),
            Some("joe@work.example".into()),
            ContextKind::Work,
            &oauth_secret,
            &base_url,
            discovered,
        )
        .expect("add google sources");
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].kind, CalendarSourceKind::GoogleCalendar);

    let config_text = std::fs::read_to_string(&config_path).expect("read config.toml");
    assert!(!config_text.contains("super-secret-refresh-token"));
    assert!(!config_text.contains("super-secret-client-secret"));

    let acc_id = &added[0].account_id;
    let stored_secret = hub
        .secrets()
        .get_secret(&google_secret_key(acc_id))
        .unwrap()
        .expect("secret stored");
    assert!(stored_secret.contains("super-secret-refresh-token"));

    hub.set_context_filter(ContextFilter::Work);
    let start = Utc
        .with_ymd_and_hms(2026, 12, 4, 15, 0, 0)
        .unwrap()
        .timestamp();
    let created = hub
        .create_event_into(
            EventDraft {
                title: "Google Meet Design".into(),
                start_epoch_secs: start,
                end_epoch_secs: start + 1800,
                location: None,
                description: None,
                repeat: SimpleRepeat::None,
                meeting_link: MeetingLinkChoice::GoogleMeet,
                extra_target_source_ids: Vec::new(),
            },
            None,
        )
        .expect("create google meet event");

    srv.join().unwrap();
    assert_eq!(
        created.meeting_links.first().map(|l| l.platform),
        Some(MeetingPlatform::GoogleMeet)
    );
    assert_eq!(
        created.meeting_links.first().map(|l| l.url.as_str()),
        Some("https://meet.google.com/ctrl-meet-xyz")
    );
}
