use super::*;

#[test]
fn today_slot_stage_carries_meeting_platform_label() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 0, 0)
        .single()
        .expect("now");
    let mut event = timed_event("meet", "Standup", 9, 0);
    event.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(event);
    hub.join_event_meeting("meet", now.timestamp())
        .expect("join stage");

    match hub.today_slot(now) {
        super::TodaySlot::Stage(line) => {
            assert_eq!(line.platform_label, "Jitsi");
        }
        other => panic!("expected stage slot, got {other:?}"),
    }
}

#[test]
fn today_agenda_classifies_past_now_and_upcoming_events() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 10, 30, 0)
        .single()
        .expect("now");
    hub.cached_events.push(timed_event("past", "Retro", 8, 0));
    hub.cached_events
        .push(timed_event("running", "Standup", 10, 0));
    hub.cached_events
        .push(timed_event("future", "Planning", 14, 0));

    let rows = hub.today_agenda(now);
    let timings: Vec<(&str, super::TodayEventTiming)> = rows
        .iter()
        .map(|row| (row.event_id.as_str(), row.timing))
        .collect();
    assert_eq!(
        timings,
        vec![
            ("past", super::TodayEventTiming::Past),
            ("running", super::TodayEventTiming::Now),
            ("future", super::TodayEventTiming::Upcoming),
        ]
    );
}

#[test]
fn today_agenda_carries_meeting_platform_label_for_joinable_events() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let now = Local
        .with_ymd_and_hms(2026, 6, 15, 9, 0, 0)
        .single()
        .expect("now");
    let mut standup = timed_event("standup", "Standup", 10, 0);
    standup.meeting_links = vec![join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(standup);
    hub.cached_events.push(timed_event("lunch", "Lunch", 12, 0));

    let rows = hub.today_agenda(now);
    let platforms: Vec<(&str, Option<&str>)> = rows
        .iter()
        .map(|row| (row.event_id.as_str(), row.platform_label))
        .collect();
    assert_eq!(platforms, vec![("standup", Some("Jitsi")), ("lunch", None)]);
}

#[test]
fn today_unread_column_sums_total_unread_across_all_visible_conversations() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert_eq!(hub.today_unread_column().total_unread, 0);

    for (idx, count) in [2u32, 3, 1, 4, 2, 5].into_iter().enumerate() {
        hub.cached_conversations.push(ConversationSummary {
            id: format!("chat-{idx}"),
            account_id: AccountId("work".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: format!("Person {idx}"),
            unread_count: count,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
    }

    let column = hub.today_unread_column();
    assert_eq!(column.rows.len(), 6);
    assert_eq!(column.total_unread, 17);
}

#[test]
fn today_unread_row_derives_monogram_initials_from_title() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "chat-ada".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada Lovelace".into(),
        unread_count: 1,
        latest_line: "Ready".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.cached_conversations.push(ConversationSummary {
        id: "chat-design".into(),
        account_id: AccountId("work".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Group,
        title: "Design".into(),
        unread_count: 2,
        latest_line: "Mockup".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("work".into()), "chat-design");

    let rows = hub.today_unread_column().rows;
    let initials: Vec<(&str, &str)> = rows
        .iter()
        .map(|row| (row.title.as_str(), row.initials.as_str()))
        .collect();
    assert_eq!(initials, vec![("Ada Lovelace", "AL"), ("Design", "DE")]);
}

#[test]
fn today_unread_row_exposes_provider_badge_and_micro_icon_from_account() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("teams".into()),
                display_name: "Teams".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("slack".into()),
                display_name: "Slack".into(),
                provider: ProviderKind::Slack,
                context: ContextKind::Work,
            },
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "chat-ada".into(),
        account_id: AccountId("teams".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada Lovelace".into(),
        unread_count: 1,
        latest_line: "Ping".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.cached_conversations.push(ConversationSummary {
        id: "chat-ops".into(),
        account_id: AccountId("slack".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Group,
        title: "Ops".into(),
        unread_count: 3,
        latest_line: "Deploy".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.fixture_today_provider_mention_or_reply(&AccountId("slack".into()), "chat-ops");

    let rows = hub.today_unread_column().rows;
    let badges: Vec<(&str, &str, crate::surface::SurfaceColor)> = rows
        .iter()
        .map(|row| {
            (
                row.title.as_str(),
                row.provider_badge,
                row.provider_micro_icon.accent,
            )
        })
        .collect();
    assert_eq!(
        badges,
        vec![
            (
                "Ada Lovelace",
                "T",
                crate::surface::SurfaceColor::Opaque(0x8C_9B_F0),
            ),
            ("Ops", "S", crate::surface::SurfaceColor::Opaque(0xD9_8A_A8),),
        ]
    );
}

#[test]
fn adding_a_today_quick_link_persists_and_lists_it() {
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

    let added = hub
        .add_today_quick_link("  Forgejo  ", "  https://git.example.lan/repos  ")
        .expect("add quick link");

    assert_eq!(added.label, "Forgejo");
    assert_eq!(added.url, "https://git.example.lan/repos");
    assert_eq!(added.host, "git.example.lan");
    assert_eq!(added.initials, "GI");
    assert_eq!(hub.today_quick_links(), vec![added.clone()]);

    let reloaded = xbabel_store::load_config(&config_path).expect("reload config");
    assert_eq!(reloaded.quick_links.len(), 1);
    assert_eq!(reloaded.quick_links[0].id, added.id);
    assert_eq!(reloaded.quick_links[0].label, "Forgejo");
    assert_eq!(reloaded.quick_links[0].url, "https://git.example.lan/repos");
}

#[test]
fn today_quick_links_filters_by_active_context() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

    hub.set_context_filter(ContextFilter::All);
    hub.add_today_quick_link("Docs", "https://docs.rs")
        .expect("add shared");

    hub.set_context_filter(ContextFilter::Work);
    hub.add_today_quick_link("Jira", "https://jira.example.com")
        .expect("add work");

    hub.set_context_filter(ContextFilter::Personal);
    hub.add_today_quick_link("News", "https://srf.ch")
        .expect("add personal");

    let personal_labels: Vec<String> = hub
        .today_quick_links()
        .into_iter()
        .map(|r| r.label)
        .collect();
    assert_eq!(personal_labels, vec!["Docs", "News"]);

    hub.set_context_filter(ContextFilter::Work);
    let work_labels: Vec<String> = hub
        .today_quick_links()
        .into_iter()
        .map(|r| r.label)
        .collect();
    assert_eq!(work_labels, vec!["Docs", "Jira"]);

    hub.set_context_filter(ContextFilter::All);
    let all_labels: Vec<String> = hub
        .today_quick_links()
        .into_iter()
        .map(|r| r.label)
        .collect();
    assert_eq!(all_labels, vec!["Docs", "Jira", "News"]);
}

#[test]
fn adding_a_quick_link_normalizes_bare_host_and_falls_back_label() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

    let row = hub
        .add_today_quick_link("   ", "docs.rs/gpui")
        .expect("add bare host");
    assert_eq!(row.url, "https://docs.rs/gpui");
    assert_eq!(row.host, "docs.rs");
    assert_eq!(row.label, "docs.rs");
    assert_eq!(row.initials, "DO");
}

#[test]
fn adding_a_quick_link_rejects_empty_and_non_http_schemes() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

    assert!(hub.add_today_quick_link("Empty", "   ").is_err());
    assert!(
        hub.add_today_quick_link("XSS", "javascript:alert(1)")
            .is_err()
    );
    assert!(
        hub.add_today_quick_link("File", "file:///etc/passwd")
            .is_err()
    );
    assert!(
        hub.add_today_quick_link("FTP", "ftp://files.example.com")
            .is_err()
    );
    assert!(hub.today_quick_links().is_empty());
}

#[test]
fn removing_a_today_quick_link_deletes_and_persists() {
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

    let first = hub
        .add_today_quick_link("Docs", "https://docs.rs")
        .expect("add first");
    let second = hub
        .add_today_quick_link("Git", "https://git.example.lan")
        .expect("add second");

    assert!(hub.remove_today_quick_link(&first.id).expect("remove"));
    assert!(!hub.remove_today_quick_link("missing-id").expect("missing"));
    assert_eq!(hub.today_quick_links(), vec![second.clone()]);

    let reloaded = xbabel_store::load_config(&config_path).expect("reload config");
    assert_eq!(reloaded.quick_links.len(), 1);
    assert_eq!(reloaded.quick_links[0].id, second.id);
}

#[test]
fn today_quick_link_url_resolves_saved_link_for_opening() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

    let added = hub
        .add_today_quick_link("Docs", "docs.rs")
        .expect("add link");
    assert_eq!(
        hub.today_quick_link_url(&added.id).as_deref(),
        Some("https://docs.rs")
    );
    assert_eq!(hub.today_quick_link_url("unknown-id"), None);
}

#[test]
fn today_quick_links_labels_are_localized_without_eszett() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

    hub.resolve_interface_language("de-CH");
    let de = [
        hub.today_quick_links_heading(),
        hub.today_quick_links_add_label(),
        hub.today_quick_links_label_placeholder(),
        hub.today_quick_links_url_placeholder(),
        hub.today_quick_links_save_label(),
        hub.today_quick_links_remove_label(),
        hub.today_quick_links_empty(),
    ];
    assert_eq!(de[1], "Link hinzufügen");
    assert_eq!(de[4], "Speichern");
    assert!(de.iter().all(|s| !s.contains('ß')));

    hub.resolve_interface_language("en");
    assert_eq!(hub.today_quick_links_heading(), "Quick Links");
    assert_eq!(hub.today_quick_links_add_label(), "Add link");
    assert_eq!(hub.today_quick_links_save_label(), "Save");
    assert_eq!(hub.today_quick_links_remove_label(), "Remove link");
}

#[test]
fn today_actions_follow_the_slot_for_the_time_they_are_given() {
    use crate::surface::TodayAction::{CommitOrEnter, Other};
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let mut standup = timed_event("standup", "Standup", 10, 0);
    standup.meeting_links = vec![super::join_link("https://meet.jit.si/standup")];
    hub.cached_events.push(standup);
    let at = |hour, minute, second| {
        Local
            .with_ymd_and_hms(2026, 6, 15, hour, minute, second)
            .single()
            .expect("now")
    };

    let during = at(10, 59, 59);
    assert!(matches!(
        hub.today_slot(during),
        super::TodaySlot::Event { .. }
    ));
    assert_eq!(
        crate::ui_calendar::today_actions_for(&hub, during),
        vec![Other, Other, CommitOrEnter]
    );
    let after = at(11, 0, 1);
    assert!(matches!(hub.today_slot(after), super::TodaySlot::Empty));
    assert_eq!(
        crate::ui_calendar::today_actions_for(&hub, after),
        vec![Other, Other]
    );
}
