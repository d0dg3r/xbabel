use super::*;

#[test]
fn boots_from_cache_filters_by_context_and_clears_hidden_selection() {
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("work-teams".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("pers-icloud".into()),
                display_name: "Personal".into(),
                provider: ProviderKind::ExternalPlugin("caldav".into()),
                context: ContextKind::Personal,
            },
        ],
        calendar_sources: vec![CalendarSourceConfig {
            id: "src-1".into(),
            account_id: AccountId("work-teams".into()),
            kind: CalendarSourceKind::OutlookTeams,
            context: ContextKind::Work,
            name: "Work".into(),
            color_hex: "#F5C542".into(),
            enabled: true,
            writable: true,
            url: String::new(),
            username: None,
        }],
        ..HubConfig::default()
    };

    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let work_ev = UnifiedEvent {
        id: "ev-work".into(),
        ical_uid: None,
        title: "Sprint Planning".into(),
        start_epoch_secs: 100,
        end_epoch_secs: 200,
        source_accounts: vec![AccountId("work-teams".into())],
        meeting_links: vec![],
        ..UnifiedEvent::default()
    };
    let personal_ev = UnifiedEvent {
        id: "ev-pers".into(),
        ical_uid: None,
        title: "Family Dinner".into(),
        start_epoch_secs: 300,
        end_epoch_secs: 400,
        source_accounts: vec![AccountId("pers-icloud".into())],
        meeting_links: vec![],
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&work_ev).expect("upsert work");
    store
        .upsert_unified_event(&personal_ev)
        .expect("upsert personal");

    let mut hub = HubController::boot(config, Box::new(store)).expect("boot hub");
    assert_eq!(hub.section(), HubSection::Today);
    assert_eq!(hub.context_filter(), ContextFilter::All);
    assert_eq!(hub.calendar_view(), CalendarView::Week);
    assert_eq!(hub.visible_events().len(), 2);

    hub.select_event("ev-pers");
    assert_eq!(hub.selected_event().map(|e| e.id.as_str()), Some("ev-pers"));

    hub.set_context_filter(ContextFilter::Work);
    let visible = hub.visible_events();
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].id, "ev-work");
    assert_eq!(hub.selected_event(), None);

    hub.set_context_filter(ContextFilter::Personal);
    assert_eq!(hub.visible_events().len(), 1);
    assert_eq!(hub.visible_events()[0].id, "ev-pers");

    hub.set_section(HubSection::Chats);
    hub.set_calendar_view(CalendarView::Agenda);
    assert_eq!(hub.section(), HubSection::Chats);
    assert_eq!(hub.calendar_view(), CalendarView::Agenda);
}

#[test]
fn stored_groups_launch_section_is_ignored_on_a_fresh_hub_start() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        launch_section: xbabel_core::HubLaunchSection::Groups,
        ..HubConfig::default()
    };
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    assert_eq!(hub.section(), HubSection::Today);
}

#[test]
fn stored_launch_sections_other_than_today_are_ignored_on_a_fresh_hub_start() {
    for launch_section in [
        xbabel_core::HubLaunchSection::Chats,
        xbabel_core::HubLaunchSection::Channels,
        xbabel_core::HubLaunchSection::Calendar,
        xbabel_core::HubLaunchSection::Personen,
        xbabel_core::HubLaunchSection::Calls,
        xbabel_core::HubLaunchSection::Drafts,
        xbabel_core::HubLaunchSection::Settings,
    ] {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            launch_section,
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.section(), HubSection::Today);
    }
}

#[test]
fn stored_groups_launch_section_stays_stored_on_a_fresh_hub_start() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        launch_section: xbabel_core::HubLaunchSection::Groups,
        ..HubConfig::default()
    };
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    assert_eq!(hub.hub_launch_section(), HubSection::Groups);
}

#[test]
fn tray_restore_shows_the_chats_surface_that_was_hidden() {
    use xbabel_core::{TrayPointer, tray_pointer_decision};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Chats);
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));
    assert!(!hub.hub_window_visible());
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Left { focused: false }));
    assert!(hub.hub_window_visible());
    assert_eq!(hub.section(), HubSection::Chats);
}

#[test]
fn switching_context_among_all_work_and_personal_keeps_the_open_section() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Chats);
    hub.set_context_filter(ContextFilter::Work);
    assert_eq!(hub.section(), HubSection::Chats);
    hub.set_context_filter(ContextFilter::Personal);
    assert_eq!(hub.section(), HubSection::Chats);
    hub.set_context_filter(ContextFilter::All);
    assert_eq!(hub.section(), HubSection::Chats);
}
