use super::*;

#[test]
fn older_chats_line_shows_on_groups_and_stays_off_channels() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.older_pages_pending
        .insert(AccountId("teams-org".into()));

    hub.set_section(HubSection::Chats);
    assert_eq!(
        hub.older_chats_label(),
        Some("Ältere Chats werden geladen…")
    );
    hub.set_section(HubSection::Groups);
    assert_eq!(
        hub.older_chats_label(),
        Some("Ältere Chats werden geladen…")
    );
    hub.set_section(HubSection::Channels);
    assert_eq!(hub.older_chats_label(), None);
}

#[test]
fn anrufen_and_video_stay_on_a_direct() {
    let work = AccountId("teams:org:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: work.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let row = |id: &str, kind: ConversationKind| ConversationSummary {
        id: id.into(),
        account_id: work.clone(),
        context: ContextKind::Work,
        kind,
        title: id.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    hub.cached_conversations
        .push(row("ada", ConversationKind::Direct));
    hub.cached_conversations
        .push(row("fam", ConversationKind::Group));
    hub.cached_conversations
        .push(row("meet", ConversationKind::MeetingChat));
    hub.cached_channels.push(ChannelSummary {
        id: "ops".into(),
        account_id: work,
        title: "Ops".into(),
        unread_count: 0,
        latest_line: String::new(),
        team_id: None,
        image: None,
    });

    let direct = hub
        .conversation_header_call_actions("ada")
        .expect("Direct offers Anrufen and Video");
    assert_eq!(direct.audio_label, "Anrufen");
    assert_eq!(direct.video_label, "Video");
    assert!(hub.conversation_header_call_actions("fam").is_none());
    assert!(hub.conversation_header_call_actions("meet").is_none());
    assert!(hub.conversation_header_call_actions("ops").is_none());
}

#[test]
fn context_inspector_projects_participant_shared_events_and_linked_mails() {
    use xbabel_core::{
        CalendarSourceConfig, CalendarSourceKind, MailMessage, PresenceStatus, ProviderKind,
        UnifiedEvent,
    };

    let acct = AccountId("teams:org:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: acct.clone(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
            display_name: "Arbeit".into(),
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: "cal-work".into(),
            account_id: acct.clone(),
            kind: CalendarSourceKind::IcsFeed,
            context: ContextKind::Work,
            name: "Work Calendar".into(),
            color_hex: "#4A8FE7".into(),
            url: String::new(),
            username: None,
            enabled: true,
            writable: false,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let now = 1_764_871_440; // 2025-12-04 18:04 UTC

    hub.cached_conversations.push(ConversationSummary {
        id: "19:mara".into(),
        account_id: acct.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Mara Lindner".into(),
        unread_count: 0,
        latest_line: "Bis gleich".into(),
        latest_from_self: false,
        presence: Some(PresenceStatus::Available),
        direct_participant_email: Some("mara@acme.example".into()),
        direct_participant_id: None,
    });
    hub.cached_events = vec![
        UnifiedEvent {
            id: "ev-shared".into(),
            ical_uid: None,
            title: "1:1 mit Mara Lindner".into(),
            start_epoch_secs: now + 900,
            end_epoch_secs: now + 2700,
            all_day_date: None,
            all_day_end_date: None,
            description: None,
            location: None,
            source_accounts: vec![acct.clone()],
            source_ids: vec!["cal-work".into()],
            read_only: false,
            rsvp_status: None,
            remote_href: None,
            etag: None,
            meeting_links: Vec::new(),
            organizer_address: None,
            attendee_addresses: Vec::new(),
        },
        UnifiedEvent {
            id: "ev-past".into(),
            ical_uid: None,
            title: "Gestern mit Mara Lindner".into(),
            start_epoch_secs: now - 7200,
            end_epoch_secs: now - 3600,
            all_day_date: None,
            all_day_end_date: None,
            description: None,
            location: None,
            source_accounts: vec![acct.clone()],
            source_ids: vec!["cal-work".into()],
            read_only: false,
            rsvp_status: None,
            remote_href: None,
            etag: None,
            meeting_links: Vec::new(),
            organizer_address: None,
            attendee_addresses: Vec::new(),
        },
        UnifiedEvent {
            id: "ev-other".into(),
            ical_uid: None,
            title: "Zahnarzt".into(),
            start_epoch_secs: now + 3600,
            end_epoch_secs: now + 5400,
            all_day_date: None,
            all_day_end_date: None,
            description: None,
            location: None,
            source_accounts: vec![acct],
            source_ids: vec!["cal-work".into()],
            read_only: false,
            rsvp_status: None,
            remote_href: None,
            etag: None,
            meeting_links: Vec::new(),
            organizer_address: None,
            attendee_addresses: Vec::new(),
        },
    ];
    hub.person_mail_index_mut()
        .ensure_person_for_email("Mara Lindner", "mara@acme.example");
    hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
        id: "mail-1".into(),
        source_id: "imap-work".into(),
        context: ContextKind::Work,
        subject: "PR #142 Review".into(),
        snippet: "Passt, können wir morgen mergen".into(),
        sent_at_epoch_secs: now - 1200,
        from: vec!["mara@acme.example".into()],
        to: Vec::new(),
        cc: Vec::new(),
        bcc: Vec::new(),
        body: None,
        attachments: Vec::new(),
    }]);
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:mara".into(),
        lines: Vec::new(),
    });

    let view = hub
        .open_context_inspector(now)
        .expect("inspector projection for open conversation");
    assert_eq!(view.display_name, "Mara Lindner");
    assert_eq!(view.initials, "ML");
    assert_eq!(view.subtitle, "Arbeit · Teams Org");
    assert_eq!(view.email.as_deref(), Some("mara@acme.example"));
    assert_eq!(view.presence, Some(PresenceStatus::Available));
    assert!(!view.local_time_label.is_empty());
    assert_eq!(view.shared_events.len(), 1);
    assert_eq!(view.shared_events[0].event_id, "ev-shared");
    assert_eq!(view.shared_events[0].title, "1:1 mit Mara Lindner");
    assert_eq!(view.shared_events[0].source_color_hex, "#4A8FE7");
    assert_eq!(view.linked_mails.len(), 1);
    assert_eq!(view.linked_mails[0].message_id, "mail-1");
    assert_eq!(view.linked_mails[0].subject, "PR #142 Review");
    assert_eq!(
        view.linked_mails[0].snippet,
        "Passt, können wir morgen mergen"
    );
    assert!(!view.linked_mails[0].date_label.is_empty());
}

#[test]
fn context_inspector_calendar_action_jumps_to_calendar() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Chats);
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:mara".into(),
        lines: Vec::new(),
    });

    hub.trigger_context_inspector_action(InspectorQuickAction::Calendar, 1_764_871_440)
        .expect("calendar quick action");
    assert_eq!(hub.section(), HubSection::Calendar);
}

#[test]
fn context_inspector_mail_action_opens_person_sheet_for_participant() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let acct = AccountId("teams:org:1".into());
    hub.cached_conversations.push(ConversationSummary {
        id: "19:mara".into(),
        account_id: acct,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Mara Lindner".into(),
        unread_count: 0,
        latest_line: "Hallo".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("mara@acme.example".into()),
        direct_participant_id: None,
    });
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:mara".into(),
        lines: Vec::new(),
    });

    hub.trigger_context_inspector_action(InspectorQuickAction::Mail, 1_764_871_440)
        .expect("mail quick action");
    let sheet = hub.person_sheet().expect("person sheet opened");
    assert_eq!(sheet.display_name, "Mara Lindner");
    assert_eq!(sheet.email.as_deref(), Some("mara@acme.example"));
}

#[test]
fn choosing_the_unified_event_row_opens_today_selects_it_and_asks_to_show_without_joining() {
    use chrono::Local;
    use xbabel_core::{
        MeetingLink, MeetingPlatform, TrayMenuRow, TrayPointer, TrayShellRequest, UnifiedEvent,
        tray_pointer_decision,
    };

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Chats);
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));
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

    let row = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .find(|row| matches!(row, TrayMenuRow::Event { id, .. } if id == "standup"))
        .expect("event row");
    let request = hub.choose_tray_row(&row).expect("choose");

    assert_eq!(request, Some(TrayShellRequest::Show));
    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(
        hub.selected_event().map(|event| event.id.as_str()),
        Some("standup")
    );
    assert!(hub.active_stage().is_none());
}

#[test]
fn choosing_hangup_while_dialing_hangs_up_and_leaves_the_window() {
    use xbabel_core::{TrayMenuRow, TrayPointer, tray_pointer_decision};

    let (mut hub, account_id) = sip_hub();
    hub.apply_reported_call(account_id, Some(CallState::Dialing));
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

    let row = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .find(|row| matches!(row, TrayMenuRow::Hangup { .. }))
        .expect("hangup");
    let request = hub.choose_tray_row(&row).expect("hangup");

    assert_eq!(request, None);
    assert!(!hub.hub_window_visible());
    assert!(hub.call_banner().is_none());
}

#[test]
fn choosing_hangup_while_connected_hangs_up_and_leaves_the_window() {
    use xbabel_core::{TrayMenuRow, TrayPointer, tray_pointer_decision};

    let (mut hub, _account_id) = sip_hub();
    let endpoint_id = hub.config().sip_endpoints[0].id.clone();
    hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
        .expect("place");
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

    let row = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .find(|row| matches!(row, TrayMenuRow::Hangup { .. }))
        .expect("hangup");
    let request = hub.choose_tray_row(&row).expect("hangup");

    assert_eq!(request, None);
    assert!(!hub.hub_window_visible());
    assert!(hub.call_banner().is_none());
}

#[test]
fn choosing_settings_opens_settings_and_asks_to_show_the_window() {
    use xbabel_core::{TrayMenuRow, TrayPointer, TrayShellRequest, tray_pointer_decision};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Chats);
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

    let row = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .find(|row| matches!(row, TrayMenuRow::Settings { .. }))
        .expect("settings");
    let request = hub.choose_tray_row(&row).expect("settings");

    assert_eq!(request, Some(TrayShellRequest::Show));
    assert_eq!(hub.section(), HubSection::Settings);
    assert!(!hub.hub_window_visible());
}

#[test]
fn quit_is_always_last_and_labelled_beenden_or_quit() {
    use xbabel_core::{InterfaceLanguage, TrayMenuRow};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let menu = hub.tray_snapshot().menu;
    assert!(matches!(
        menu.last(),
        Some(TrayMenuRow::Quit { label }) if label == "Beenden"
    ));

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    let menu = hub.tray_snapshot().menu;
    assert!(matches!(
        menu.last(),
        Some(TrayMenuRow::Quit { label }) if label == "Quit"
    ));
}

#[test]
fn choosing_quit_asks_the_shell_to_end_the_process_without_hiding() {
    use xbabel_core::{TrayMenuRow, TrayShellRequest};

    let (mut hub, _account_id) = sip_hub();
    assert!(hub.hub_window_visible());

    let row = hub
        .tray_snapshot()
        .menu
        .into_iter()
        .find(|row| matches!(row, TrayMenuRow::Quit { .. }))
        .expect("quit");
    let request = hub.choose_tray_row(&row).expect("quit");

    assert_eq!(request, Some(TrayShellRequest::EndProcess));
    assert!(hub.hub_window_visible());
}

#[test]
fn settings_catalog_keeps_its_fields_and_gains_no_hidden_start_or_quit_switch() {
    use xbabel_core::InterfaceLanguage;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert_eq!(
        hub.settings_fields(SettingsArea::Startup),
        vec![SettingsField::StartAtLogin, SettingsField::LaunchSection]
    );
    assert_eq!(
        hub.settings_fields(SettingsArea::Accounts),
        vec![SettingsField::AccountConnect, SettingsField::AccountRemove]
    );
    assert_eq!(
        hub.settings_fields(SettingsArea::Hub),
        vec![
            SettingsField::WorkDefaultCalendar,
            SettingsField::PersonalDefaultCalendar,
            SettingsField::WorkQuietHours,
            SettingsField::PersonalQuietHours,
            SettingsField::JitsiBaseUrl,
            SettingsField::InterfaceLanguage,
            SettingsField::HubTextSize,
        ]
    );
    hub.set_settings_search_query("beenden");
    assert!(hub.settings_search_hits().is_empty());
    hub.set_settings_search_query("versteckt");
    assert!(hub.settings_search_hits().is_empty());
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    hub.set_settings_search_query("quit");
    assert!(hub.settings_search_hits().is_empty());
    hub.set_settings_search_query("hidden");
    assert!(hub.settings_search_hits().is_empty());
}

#[test]
fn sending_fenced_code_exposes_code_block_immediately_on_open_thread() {
    let (mut hub, org) = hub_with_org_call_and_chats();
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "c1".into(),
                account_id: org,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages("c1", Vec::new(), 1_000),
    );
    hub.refresh_live_inbox();
    hub.open_conversation("c1").expect("open");

    hub.send_conversation_text("c1", "Check\n```rust\nlet x = 1;\n```")
        .expect("send");

    let blocks = hub.open_code_blocks();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].language.as_deref(), Some("rust"));
    assert_eq!(blocks[0].copy_source, "let x = 1;");
}

#[test]
fn insert_code_fence_targets_empty_line_inside_fence() {
    assert_eq!(insert_code_fence(""), ("```\n\n```".to_string(), 1));
    assert_eq!(
        insert_code_fence("Look"),
        ("Look\n```\n\n```".to_string(), 2)
    );
}

#[test]
fn adaptive_card_summary_extracts_text_blocks_and_facts() {
    let card = r#"{"type":"AdaptiveCard","body":[{"type":"TextBlock","text":"Install GitHub"},{"type":"FactSet","facts":[{"title":"Repo","value":"xbabel"}]}]}"#;
    assert_eq!(
        summarize_adaptive_card(card),
        vec!["Install GitHub".to_string(), "Repo: xbabel".to_string()]
    );
}

#[test]
fn adaptive_card_summary_strips_mention_html_and_joins_rich_text_inlines() {
    let card = r#"{"type":"AdaptiveCard","body":[{"type":"TextBlock","text":"Hi <span itemtype=\"http://schema.skype.com/Mention\">Jo Example</span> 👋"},{"type":"RichTextBlock","inlines":[{"type":"TextRun","text":"Run "},{"type":"TextRun","text":"@GitHub subscribe"}]}]}"#;
    assert_eq!(
        summarize_adaptive_card(card),
        vec![
            "Hi Jo Example 👋".to_string(),
            "Run @GitHub subscribe".to_string()
        ]
    );
}

/// The Personal list is read every few seconds and may be older than the chat just opened: that
/// chat must stay until the list names it, then follow the list again.
#[test]
fn a_new_personal_chat_stays_while_the_list_does_not_name_it_yet() {
    use xbabel_core::DirectoryPerson;
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let personal = AccountId("teams-personal".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: personal.clone(),
            display_name: "Privat".into(),
            provider: ProviderKind::TeamsPersonal,
            context: ContextKind::Personal,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let provider = TeamsPersonalLibraryChat::connected(personal.clone(), Vec::new());
    let listing = provider.clone();
    hub.attach_personal_library_chat(provider);
    hub.set_section(HubSection::Chats);
    let (created, _) = hub
        .open_directory_person(&DirectoryPerson {
            id: "8:orgid:ada".into(),
            account_id: personal,
            display_name: "Ada".into(),
            email: None,
        })
        .expect("open");
    // Teams names another chat in every list; only the new one is missing.
    let bob = ConversationSummary {
        id: "19:uni01_bob@thread.v2".into(),
        title: "Bob".into(),
        ..created.clone()
    };
    let shown = |hub: &HubController| {
        hub.visible_conversations()
            .iter()
            .any(|chat| chat.id == created.id)
    };

    for _ in 0..2 {
        listing.stage_background_listing(vec![bob.clone()]);
        hub.apply_background_inbox_refresh(12);
        assert!(shown(&hub));
        assert_eq!(
            hub.open_thread().map(|open| open.conversation_id.as_str()),
            Some(created.id.as_str())
        );
    }

    listing.stage_background_listing(vec![bob.clone(), created.clone()]);
    hub.apply_background_inbox_refresh(12);
    assert!(shown(&hub));
    listing.stage_background_listing(vec![bob.clone()]);
    hub.apply_background_inbox_refresh(12);
    assert!(!shown(&hub), "the list named it once, so it decides again");
}

/// The list is read every few seconds; a refused opening must stay readable longer than that.
#[test]
fn a_refused_opening_stays_on_the_status_line_over_the_next_list() {
    use super::blocking_fake::{BlockingFake, Calls, Gate};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let account = AccountId("teams-personal".into());
    // The fake has no people to open, so every opening is refused.
    hub.attach_chat_provider(Box::new(BlockingFake::new(
        &account,
        Gate::open(),
        Calls::default(),
    )));
    hub.open_directory_person(&xbabel_core::DirectoryPerson {
        id: "8:orgid:ada".into(),
        account_id: account,
        display_name: "Ada".into(),
        email: None,
    })
    .expect_err("refused");
    assert!(hub.open_thread().is_none());
    let shown = hub.shown_status_error().expect("the refusal is shown");

    hub.refresh_live_inbox();

    assert_eq!(hub.shown_status_error(), Some(shown));
}
