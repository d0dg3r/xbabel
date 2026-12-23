use super::*;

#[test]
fn stale_direct_presence_is_requested_again_after_a_minute() {
    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: Some("ada-guid".into()),
            }],
        )
        .with_canned_direct_presence("ada-guid", PresenceStatus::Available),
    );
    hub.refresh_live_inbox();
    hub.set_presence_clock(1_000);
    hub.request_missing_direct_presence();
    assert!(hub.apply_background_direct_presence());
    hub.set_presence_clock(1_030);
    hub.request_missing_direct_presence();
    assert!(
        !hub.apply_background_direct_presence(),
        "thirty seconds is still fresh"
    );
    hub.set_presence_clock(1_061);
    hub.request_missing_direct_presence();
    assert!(hub.apply_background_direct_presence());
}

#[test]
fn incoming_live_presence_update_updates_participant_presence() {
    use xbabel_teams::org_realtime::OrgPresenceUpdate;

    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.apply_live_teams_event(LiveTeamsEvent::OrgPresence {
        account_id: org.clone(),
        updates: vec![OrgPresenceUpdate {
            participant_id: "ada-guid".into(),
            status: Some(PresenceStatus::InCall),
            device_unstated: false,
        }],
    });

    assert_eq!(
        hub.participant_presence(&org, "ada-guid"),
        Some(PresenceStatus::InCall)
    );
}

#[test]
fn chat_row_and_inspector_show_presence_for_the_participant_id() {
    use xbabel_teams::org_realtime::OrgPresenceUpdate;

    let (mut hub, org) = hub_with_org_call_and_chats();
    for chat in &mut hub.cached_conversations {
        if chat.id == "19:ada_me@unq.gbl.spaces" {
            chat.direct_participant_id = Some("ada-guid".into());
            chat.direct_participant_email = None;
        }
    }
    hub.apply_live_teams_event(LiveTeamsEvent::OrgPresence {
        account_id: org,
        updates: vec![OrgPresenceUpdate {
            participant_id: "ada-guid".into(),
            status: Some(PresenceStatus::InCall),
            device_unstated: false,
        }],
    });
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:ada_me@unq.gbl.spaces".into(),
        lines: Vec::new(),
    });

    let row = hub
        .chat_list_rows()
        .into_iter()
        .find(|row| row.conversation_id == "19:ada_me@unq.gbl.spaces")
        .expect("ada row");
    assert_eq!(row.presence, Some(PresenceStatus::InCall));
    let inspector = hub
        .open_context_inspector(1_700_000_000)
        .expect("inspector");
    assert_eq!(inspector.presence, Some(PresenceStatus::InCall));
}

#[test]
fn interface_language_switches_tray_missing_sentence_without_clearing_shortcuts() {
    use xbabel_core::RecordingHotkeys;

    let keys = RecordingHotkeys::default();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.attach_hotkeys(Box::new(keys.clone()));
    hub.install_default_call_hotkeys().expect("shortcuts");
    let bound = keys.bindings();

    assert_eq!(
        hub.tray_service_missing(),
        Some("Kein Tray-Dienst gebunden")
    );
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    assert_eq!(hub.tray_service_missing(), Some("No tray service is bound"));
    assert_eq!(keys.bindings(), bound);
}

#[test]
fn missing_tray_service_still_places_a_call_with_the_existing_hotkey_sentence() {
    use xbabel_core::SipTransport;
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let endpoint_id = hub
        .add_sip_account(
            "Home",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");

    assert_eq!(
        hub.tray_service_missing(),
        Some("Kein Tray-Dienst gebunden")
    );
    hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
        .expect("place");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    let missing = hub
        .install_default_call_hotkeys()
        .expect_err("no shortcut surface");
    assert_eq!(missing.message, "Keine Hotkey-Oberfläche gebunden");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    let missing_en = hub
        .install_default_call_hotkeys()
        .expect_err("no shortcut surface");
    assert_eq!(missing_en.message, "No hotkey surface is bound");
}

#[test]
fn chat_list_row_exposes_provider_micro_icon_presence_unread_and_selected_state() {
    let slack = AccountId("slack:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: slack.clone(),
            display_name: "Acme Slack".into(),
            provider: ProviderKind::Slack,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_section(HubSection::Chats);
    hub.cached_conversations.push(ConversationSummary {
        id: "slack-dm".into(),
        account_id: slack,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Mara Vance".into(),
        unread_count: 3,
        latest_line: "@joe Deploy läuft".into(),
        latest_from_self: false,
        presence: Some(PresenceStatus::Available),
        direct_participant_email: Some("mara@acme.test".into()),
        direct_participant_id: None,
    });
    assert!(hub.step_chat_selection_by_key("j", false));

    let row = hub.chat_list_rows().into_iter().next().expect("row");
    assert_eq!(row.title, "Mara Vance");
    assert_eq!(row.provider, ProviderKind::Slack);
    assert_eq!(
        row.provider_micro_icon,
        crate::surface::provider_micro_icon(&ProviderKind::Slack)
    );
    assert_eq!(row.presence, Some(PresenceStatus::Available));
    assert_eq!(row.unread_count, 3);
    assert!(row.mentioned);
    assert!(row.selected);
}

#[test]
fn open_context_inspector_uses_canonical_call_presence_label() {
    let acct = AccountId("teams:org:1".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "19:mara".into(),
        account_id: acct,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Mara Lindner".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: Some(PresenceStatus::InCall),
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:mara".into(),
        lines: Vec::new(),
    });

    let de = hub.open_context_inspector(1_764_871_440).expect("de");
    assert_eq!(de.presence_label, "Im Call");

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    let en = hub.open_context_inspector(1_764_871_440).expect("en");
    assert_eq!(en.presence_label, "In Call");
}

#[test]
fn hidden_idle_hub_keeps_the_tray_icon_on_the_xbabel_glyph() {
    use xbabel_core::{TrayPointer, tray_pointer_decision};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

    assert!(!hub.hub_window_visible());
    assert!(hub.call_banner().is_none());
    let snapshot = hub.tray_snapshot();
    assert!(snapshot.shown);
    assert_eq!(snapshot.glyph, "xbabel");
}

#[test]
fn ringing_call_asks_for_tray_attention_without_a_call_emblem() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.receive_incoming_call(&AccountId("work".into()), 12);

    let snapshot = hub.tray_snapshot();
    assert!(snapshot.shown);
    assert_eq!(snapshot.glyph, "xbabel");
    assert!(snapshot.attention);
    assert!(!snapshot.call_emblem);
}

#[test]
fn dialing_call_shows_the_tray_call_emblem_without_attention() {
    use xbabel_core::CallState;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.apply_reported_call(AccountId("work".into()), Some(CallState::Dialing));

    let snapshot = hub.tray_snapshot();
    assert!(snapshot.shown);
    assert_eq!(snapshot.glyph, "xbabel");
    assert!(!snapshot.attention);
    assert!(snapshot.call_emblem);
}

#[test]
fn connected_call_shows_the_tray_call_emblem_without_attention() {
    use xbabel_core::CallState;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.apply_reported_call(AccountId("work".into()), Some(CallState::Connected));

    let snapshot = hub.tray_snapshot();
    assert!(snapshot.shown);
    assert_eq!(snapshot.glyph, "xbabel");
    assert!(!snapshot.attention);
    assert!(snapshot.call_emblem);
}

#[test]
fn meeting_stage_alone_leaves_the_tray_glyph_plain() {
    use xbabel_core::{MeetingLink, MeetingPlatform, UnifiedEvent};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_events.push(UnifiedEvent {
        id: "standup".into(),
        title: "Standup".into(),
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/standup".into(),
        }],
        ..UnifiedEvent::default()
    });
    hub.join_event_meeting("standup", 1_700_000_000)
        .expect("join");

    assert!(hub.active_stage().is_some());
    assert!(hub.call_banner().is_none());
    let snapshot = hub.tray_snapshot();
    assert!(snapshot.shown);
    assert_eq!(snapshot.glyph, "xbabel");
    assert!(!snapshot.attention);
    assert!(!snapshot.call_emblem);
}

#[test]
fn tray_unread_text_counts_conversations_and_channels_in_every_context() {
    use xbabel_core::ContextFilter;

    let work = AccountId("work".into());
    let personal = AccountId("personal".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: personal.clone(),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_context_filter(ContextFilter::Work);
    hub.cached_conversations
        .push(direct_summary(&work, "ada", ContextKind::Work, 4));
    hub.cached_conversations
        .push(direct_summary(&personal, "mia", ContextKind::Personal, 100));
    hub.cached_conversations
        .push(direct_summary(&work, "bob", ContextKind::Work, 0));
    hub.cached_channels.push(channel_summary(&work, "ops", 2));
    hub.cached_channels
        .push(channel_summary(&personal, "family", 0));

    assert_eq!(hub.tray_snapshot().unread_text.as_deref(), Some("3"));
}

#[test]
fn tray_unread_text_is_absent_when_nothing_is_unread() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(direct_summary(
        &AccountId("work".into()),
        "ada",
        ContextKind::Work,
        0,
    ));

    assert_eq!(hub.tray_snapshot().unread_text, None);
}

#[test]
fn tray_unread_text_shows_99_plus_from_100() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let account = AccountId("work".into());
    for index in 0..100 {
        hub.cached_conversations.push(direct_summary(
            &account,
            &index.to_string(),
            ContextKind::Work,
            1,
        ));
    }

    assert_eq!(hub.tray_snapshot().unread_text.as_deref(), Some("99+"));
}

#[test]
fn tray_unread_text_shows_the_count_through_99() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let account = AccountId("work".into());
    for index in 0..99 {
        hub.cached_conversations.push(direct_summary(
            &account,
            &index.to_string(),
            ContextKind::Work,
            1,
        ));
    }

    assert_eq!(hub.tray_snapshot().unread_text.as_deref(), Some("99"));
}

#[test]
fn tray_unread_text_stays_during_quiet_hours() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.config.work_quiet_hours.enabled = true;
    hub.config.work_quiet_hours.active_start_hour = 0;
    hub.config.work_quiet_hours.active_end_hour = 0;
    hub.config.personal_quiet_hours.enabled = true;
    hub.config.personal_quiet_hours.active_start_hour = 0;
    hub.config.personal_quiet_hours.active_end_hour = 0;
    hub.cached_conversations.push(direct_summary(
        &AccountId("work".into()),
        "ada",
        ContextKind::Work,
        3,
    ));

    assert_eq!(hub.tray_snapshot().unread_text.as_deref(), Some("1"));
}

#[test]
fn tray_tooltip_is_xbabel_in_german_and_english() {
    use xbabel_core::InterfaceLanguage;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_interface_language(InterfaceLanguage::German)
        .expect("german");
    assert_eq!(hub.interface_language(), InterfaceLanguage::German);
    assert_eq!(hub.tray_snapshot().tooltip, "xbabel");

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    assert_eq!(hub.interface_language(), InterfaceLanguage::English);
    assert_eq!(hub.tray_snapshot().tooltip, "xbabel");
}

#[test]
fn tray_menu_lists_the_unified_event_title_when_the_today_slot_is_that_event() {
    use chrono::Local;
    use xbabel_core::{MeetingLink, MeetingPlatform, TrayMenuRow, UnifiedEvent};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local::now().timestamp();
    hub.cached_events.push(UnifiedEvent {
        id: "standup".into(),
        title: "Standup".into(),
        start_epoch_secs: now - 30,
        end_epoch_secs: now + 3_600,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/standup".into(),
        }],
        ..UnifiedEvent::default()
    });
    hub.cached_events.push(UnifiedEvent {
        id: "later".into(),
        title: "Spaeter".into(),
        start_epoch_secs: now + 7_200,
        end_epoch_secs: now + 10_800,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/later".into(),
        }],
        ..UnifiedEvent::default()
    });

    let event_rows: Vec<_> = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .filter_map(|row| match row {
            TrayMenuRow::Event { id, label } => Some((id, label)),
            TrayMenuRow::Answer { .. }
            | TrayMenuRow::Reject { .. }
            | TrayMenuRow::Mute { .. }
            | TrayMenuRow::Hangup { .. }
            | TrayMenuRow::Separator
            | TrayMenuRow::Settings { .. }
            | TrayMenuRow::Quit { .. }
            | TrayMenuRow::Presence { .. }
            | TrayMenuRow::PresenceChoice { .. } => None,
        })
        .collect();
    assert_eq!(event_rows, vec![("standup".into(), "Standup".into())]);
}

#[test]
fn tray_menu_omits_the_unified_event_while_a_call_owns_the_today_slot() {
    use chrono::Local;
    use xbabel_core::{MeetingLink, MeetingPlatform, TrayMenuRow, UnifiedEvent};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local::now().timestamp();
    hub.cached_events.push(UnifiedEvent {
        id: "standup".into(),
        title: "Standup".into(),
        start_epoch_secs: now - 30,
        end_epoch_secs: now + 3_600,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/standup".into(),
        }],
        ..UnifiedEvent::default()
    });
    hub.receive_incoming_call(&AccountId("work".into()), 10);

    assert!(matches!(
        hub.today_slot(Local::now()),
        TodaySlot::Call { .. }
    ));
    assert!(
        hub.tray_snapshot()
            .menu
            .iter()
            .all(|row| { !matches!(row, TrayMenuRow::Event { label, .. } if label == "Standup") })
    );
}

#[test]
fn tray_menu_omits_the_unified_event_while_a_meeting_stage_owns_the_today_slot() {
    use chrono::Local;
    use xbabel_core::{MeetingLink, MeetingPlatform, TrayMenuRow, UnifiedEvent};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local::now().timestamp();
    hub.cached_events.push(UnifiedEvent {
        id: "standup".into(),
        title: "Standup".into(),
        start_epoch_secs: now - 30,
        end_epoch_secs: now + 3_600,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/standup".into(),
        }],
        ..UnifiedEvent::default()
    });
    hub.join_event_meeting("standup", now).expect("join");

    assert!(matches!(hub.today_slot(Local::now()), TodaySlot::Stage(_)));
    assert!(
        hub.tray_snapshot()
            .menu
            .iter()
            .all(|row| { !matches!(row, TrayMenuRow::Event { label, .. } if label == "Standup") })
    );
}

#[test]
fn tray_menu_always_includes_settings_with_the_hub_label() {
    use xbabel_core::{InterfaceLanguage, TrayMenuRow};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let german: Vec<_> = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .filter_map(|row| match row {
            TrayMenuRow::Settings { label } => Some(label),
            _ => None,
        })
        .collect();
    assert_eq!(german, vec!["Einstellungen".to_string()]);

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    let english: Vec<_> = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .filter_map(|row| match row {
            TrayMenuRow::Settings { label } => Some(label),
            _ => None,
        })
        .collect();
    assert_eq!(english, vec!["Settings".to_string()]);
}

#[test]
fn tray_separator_sits_above_settings_only_when_a_row_precedes_it() {
    use chrono::Local;
    use xbabel_core::{MeetingLink, MeetingPlatform, TrayMenuRow, UnifiedEvent};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert!(
        !hub.tray_snapshot()
            .menu
            .iter()
            .any(|row| matches!(row, TrayMenuRow::Separator))
    );

    let now = Local::now().timestamp();
    hub.cached_events.push(UnifiedEvent {
        id: "standup".into(),
        title: "Standup".into(),
        start_epoch_secs: now - 30,
        end_epoch_secs: now + 3_600,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/standup".into(),
        }],
        ..UnifiedEvent::default()
    });
    let menu = hub.tray_snapshot().menu;
    let settings_at = menu
        .iter()
        .position(|row| matches!(row, TrayMenuRow::Settings { .. }))
        .expect("settings");
    assert!(settings_at > 0);
    assert!(matches!(menu[settings_at - 1], TrayMenuRow::Separator));
}

#[test]
fn tray_menu_has_no_open_row_sign_out_or_notification_list() {
    use xbabel_core::TrayMenuRow;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert_eq!(
        hub.tray_snapshot().menu,
        vec![
            TrayMenuRow::Settings {
                label: "Einstellungen".into(),
            },
            TrayMenuRow::Quit {
                label: "Beenden".into(),
            },
        ]
    );

    hub.receive_incoming_call(&AccountId("work".into()), 10);
    let labels = menu_labels(&hub.tray_snapshot().menu);
    for banned in [
        "Open",
        "Öffnen",
        "Abmelden",
        "Sign out",
        "Benachrichtigungen",
        "Notifications",
    ] {
        assert!(
            labels.iter().all(|label| label != banned),
            "{banned} in {labels:?}"
        );
    }
}

#[test]
fn tray_presence_submenu_appears_only_when_a_connected_account_can_accept() {
    use xbabel_core::{InterfaceLanguage, PresenceStatus, SessionHealth, TrayMenuRow};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.config.work_quiet_hours.enabled = true;
    hub.config.personal_quiet_hours.enabled = true;
    let work = AccountId("work".into());
    hub.config.accounts.push(AccountConfig {
        id: work.clone(),
        display_name: "Arbeit".into(),
        provider: ProviderKind::TeamsOrg,
        context: ContextKind::Work,
    });
    hub.attach_presence_provider(Box::new(RecordingPresence::new(
        work.clone(),
        PresenceStatus::Available,
        false,
    )));

    assert!(tray_presence(&hub.tray_snapshot().menu).is_none());

    hub.attach_presence_provider(Box::new(RecordingPresence::new(
        work.clone(),
        PresenceStatus::Available,
        true,
    )));
    hub.observe_session_health(&work, SessionHealth::Offline);
    assert!(tray_presence(&hub.tray_snapshot().menu).is_none());

    hub.observe_session_health(&work, SessionHealth::Connected);
    let (title, labels) = tray_presence(&hub.tray_snapshot().menu).expect("submenu");
    assert_eq!(title, "Erreichbarkeit");
    assert_eq!(
        labels,
        vec![
            (PresenceStatus::Available, "Verfügbar".to_string()),
            (PresenceStatus::Busy, "Beschäftigt".to_string()),
            (PresenceStatus::Away, "Abwesend".to_string()),
            (PresenceStatus::Offline, "Offline".to_string()),
        ]
    );
    assert!(presence_menu_has_no_quiet_hours(&hub));
    assert!(matches!(
        hub.tray_snapshot().menu.as_slice(),
        [
            TrayMenuRow::Presence { .. },
            TrayMenuRow::Separator,
            TrayMenuRow::Settings { .. },
            TrayMenuRow::Quit { .. },
        ]
    ));

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    let (title, labels) = tray_presence(&hub.tray_snapshot().menu).expect("submenu");
    assert_eq!(title, "Presence");
    assert_eq!(
        labels,
        vec![
            (PresenceStatus::Available, "Available".to_string()),
            (PresenceStatus::Busy, "Busy".to_string()),
            (PresenceStatus::Away, "Away".to_string()),
            (PresenceStatus::Offline, "Offline".to_string()),
        ]
    );
    assert!(presence_menu_has_no_quiet_hours(&hub));
}

#[test]
fn tray_presence_marks_one_choice_only_when_publishing_accounts_agree() {
    use xbabel_core::{PresenceStatus, SessionHealth, TrayMenuRow};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let work = AccountId("work".into());
    let personal = AccountId("personal".into());
    let observe = AccountId("observe".into());
    for (id, name) in [
        (work.clone(), "Arbeit"),
        (personal.clone(), "Privat"),
        (observe.clone(), "Nur lesen"),
    ] {
        hub.config.accounts.push(AccountConfig {
            id,
            display_name: name.into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        });
    }
    let (work_presence, work_state) =
        RecordingPresence::sharing(work.clone(), PresenceStatus::Available, true);
    let (personal_presence, personal_state) =
        RecordingPresence::sharing(personal.clone(), PresenceStatus::Busy, true);
    let (observe_presence, observe_state) =
        RecordingPresence::sharing(observe.clone(), PresenceStatus::Offline, false);
    hub.attach_presence_provider(Box::new(work_presence));
    hub.attach_presence_provider(Box::new(personal_presence));
    hub.attach_presence_provider(Box::new(observe_presence));
    for id in [&work, &personal, &observe] {
        hub.observe_session_health(id, SessionHealth::Connected);
    }

    assert_eq!(
        presence_marks(&hub.tray_snapshot().menu),
        vec![
            (PresenceStatus::Available, false),
            (PresenceStatus::Busy, false),
            (PresenceStatus::Away, false),
            (PresenceStatus::Offline, false),
        ]
    );

    personal_state.borrow_mut().status = PresenceStatus::Available;
    assert_eq!(
        presence_marks(&hub.tray_snapshot().menu),
        vec![
            (PresenceStatus::Available, true),
            (PresenceStatus::Busy, false),
            (PresenceStatus::Away, false),
            (PresenceStatus::Offline, false),
        ]
    );

    let request = hub
        .choose_tray_row(&TrayMenuRow::PresenceChoice {
            status: PresenceStatus::Away,
        })
        .expect("pick");
    assert_eq!(request, None);
    assert_eq!(work_state.borrow().status, PresenceStatus::Away);
    assert_eq!(personal_state.borrow().status, PresenceStatus::Away);
    assert_eq!(observe_state.borrow().status, PresenceStatus::Offline);
    assert_eq!(
        presence_marks(&hub.tray_snapshot().menu),
        vec![
            (PresenceStatus::Available, false),
            (PresenceStatus::Busy, false),
            (PresenceStatus::Away, true),
            (PresenceStatus::Offline, false),
        ]
    );
}

#[test]
fn tray_presence_locks_during_a_call_and_stays_usable_for_a_meeting_stage() {
    use chrono::Local;
    use xbabel_core::{
        CallState, MeetingLink, MeetingPlatform, PresenceStatus, TrayMenuRow, UnifiedEvent,
    };

    let (mut hub, state) = hub_with_publishing_presence(PresenceStatus::Busy);
    let work = AccountId("work".into());
    hub.receive_incoming_call(&work, 10);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::RingingIncoming)
    );
    assert_eq!(
        presence_choice_rows(&hub.tray_snapshot().menu),
        locked_in_call_rows("Im Call", "Verfügbar", "Beschäftigt", "Abwesend", "Offline")
    );
    hub.choose_tray_row(&TrayMenuRow::PresenceChoice {
        status: PresenceStatus::Available,
    })
    .expect("locked pick");
    assert_eq!(state.borrow().status, PresenceStatus::Busy);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::RingingIncoming)
    );

    hub.apply_reported_call(work.clone(), Some(CallState::Dialing));
    assert_eq!(
        presence_choice_rows(&hub.tray_snapshot().menu),
        locked_in_call_rows("Im Call", "Verfügbar", "Beschäftigt", "Abwesend", "Offline")
    );

    hub.apply_reported_call(work, Some(CallState::Connected));
    assert_eq!(
        presence_choice_rows(&hub.tray_snapshot().menu),
        locked_in_call_rows("Im Call", "Verfügbar", "Beschäftigt", "Abwesend", "Offline")
    );
    hub.set_interface_language(xbabel_core::InterfaceLanguage::English)
        .expect("english");
    assert_eq!(
        presence_choice_rows(&hub.tray_snapshot().menu),
        locked_in_call_rows("In Call", "Available", "Busy", "Away", "Offline")
    );
    hub.choose_tray_row(&TrayMenuRow::PresenceChoice {
        status: PresenceStatus::Away,
    })
    .expect("locked pick");
    assert_eq!(state.borrow().status, PresenceStatus::Busy);
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );

    let (mut stage_hub, stage_state) = hub_with_publishing_presence(PresenceStatus::Busy);
    let now = Local::now().timestamp();
    stage_hub.cached_events.push(UnifiedEvent {
        id: "standup".into(),
        title: "Standup".into(),
        start_epoch_secs: now - 30,
        end_epoch_secs: now + 3_600,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/standup".into(),
        }],
        ..UnifiedEvent::default()
    });
    stage_hub.join_event_meeting("standup", now).expect("join");
    assert!(stage_hub.active_stage().is_some());
    assert!(stage_hub.call_banner().is_none());
    assert_eq!(
        presence_choice_rows(&stage_hub.tray_snapshot().menu),
        vec![
            (PresenceStatus::Available, "Verfügbar".into(), false, false),
            (PresenceStatus::Busy, "Beschäftigt".into(), true, false),
            (PresenceStatus::Away, "Abwesend".into(), false, false),
            (PresenceStatus::Offline, "Offline".into(), false, false),
        ]
    );
    stage_hub
        .choose_tray_row(&TrayMenuRow::PresenceChoice {
            status: PresenceStatus::Away,
        })
        .expect("usable pick");
    assert_eq!(stage_state.borrow().status, PresenceStatus::Away);
}

#[test]
fn tray_presence_restores_the_pre_call_agreement_only_in_the_running_hub() {
    use xbabel_core::PresenceStatus;

    let (mut agreed, work_state, personal_state) =
        publishing_pair(PresenceStatus::Away, PresenceStatus::Away);
    let work = AccountId("work".into());
    agreed.attach_call_provider(Box::new(StubCall {
        account_id: work.clone(),
    }));
    agreed.receive_incoming_call(&work, 10);
    assert!(
        presence_choice_rows(&agreed.tray_snapshot().menu)
            .iter()
            .any(|(status, _, marked, locked)| {
                *status == PresenceStatus::InCall && *marked && *locked
            })
    );
    work_state.borrow_mut().status = PresenceStatus::InCall;
    personal_state.borrow_mut().status = PresenceStatus::InCall;
    agreed.reject_call(&work).expect("end");
    assert!(agreed.call_banner().is_none());
    assert_eq!(work_state.borrow().status, PresenceStatus::Away);
    assert_eq!(personal_state.borrow().status, PresenceStatus::Away);
    assert_eq!(
        presence_choice_rows(&agreed.tray_snapshot().menu),
        vec![
            (PresenceStatus::Available, "Verfügbar".into(), false, false),
            (PresenceStatus::Busy, "Beschäftigt".into(), false, false),
            (PresenceStatus::Away, "Abwesend".into(), true, false),
            (PresenceStatus::Offline, "Offline".into(), false, false),
        ]
    );
    assert_stored_configuration_has_no_presence(&agreed);

    let (mut split, work_state, personal_state) =
        publishing_pair(PresenceStatus::Available, PresenceStatus::Busy);
    split.attach_call_provider(Box::new(StubCall {
        account_id: work.clone(),
    }));
    split.receive_incoming_call(&work, 10);
    work_state.borrow_mut().status = PresenceStatus::InCall;
    personal_state.borrow_mut().status = PresenceStatus::InCall;
    split.reject_call(&work).expect("end");
    assert!(split.call_banner().is_none());
    assert_eq!(work_state.borrow().status, PresenceStatus::InCall);
    assert_eq!(personal_state.borrow().status, PresenceStatus::InCall);
    assert_eq!(
        presence_choice_rows(&split.tray_snapshot().menu),
        vec![
            (PresenceStatus::Available, "Verfügbar".into(), false, false),
            (PresenceStatus::Busy, "Beschäftigt".into(), false, false),
            (PresenceStatus::Away, "Abwesend".into(), false, false),
            (PresenceStatus::Offline, "Offline".into(), false, false),
        ]
    );
    assert_stored_configuration_has_no_presence(&split);
}
