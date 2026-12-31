use super::event_answer::answer_selected_event;
use super::*;

#[test]
fn rail_lists_heute_directly_above_calendar() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let top: Vec<(HubSection, String)> = hub
        .area_rail()
        .into_iter()
        .take(2)
        .map(|entry| (entry.section, entry.hover_name))
        .collect();
    assert_eq!(
        top,
        vec![
            (HubSection::Today, "Heute".to_string()),
            (HubSection::Calendar, "Kalender".to_string()),
        ]
    );
}

#[test]
fn calendar_heute_moves_anchor_to_the_local_day() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 1, 5).unwrap());
    let now = Local.with_ymd_and_hms(2026, 6, 15, 9, 30, 0).unwrap();
    hub.jump_today(now);
    assert_eq!(
        hub.anchor_date(),
        NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()
    );
}

#[test]
fn calendar_heute_leaves_the_section_on_calendar() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Calendar);
    let now = Local.with_ymd_and_hms(2026, 6, 15, 9, 30, 0).unwrap();
    hub.jump_today(now);
    assert_eq!(hub.section(), HubSection::Calendar);
}

#[test]
fn adds_ics_and_caldav_sources_storing_password_only_in_secret_store() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use xbabel_calendar::caldav::DiscoveredCalendar;
    use xbabel_store::{InMemorySecretStore, load_config};

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock ics");
    let addr = listener.local_addr().expect("addr");
    let handle = std::thread::spawn(move || {
        if let Ok((mut s, _)) = listener.accept() {
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf);
            // Tomorrow: the sync drops what ended longer ago than its window.
            let day = (chrono::Utc::now() + chrono::Duration::days(1)).format("%Y%m%d");
            let body = format!(
                "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:ics-1@xbabel\r\nSUMMARY:Synced Holiday\r\nDTSTART:{day}T120000Z\r\nDTEND:{day}T130000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
            );
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = s.write_all(resp.as_bytes());
        }
    });

    let dir = tempfile::tempdir().expect("tempdir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let secrets = InMemorySecretStore::default();

    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(secrets),
    )
    .expect("boot");

    let ics_id = hub
        .add_ics_source(
            "Holidays",
            &format!("http://{addr}/holidays.ics"),
            ContextKind::Personal,
            "#2DD4BF",
        )
        .expect("add ics");

    hub.add_caldav_sources(
        "iCloud",
        "joe@icloud.example.com",
        "super-secret-app-pw",
        ContextKind::Personal,
        vec![DiscoveredCalendar {
            name: "Family".into(),
            url: "https://caldav.icloud.com/123/calendars/family/".into(),
            color_hex: "#F5C542".into(),
            writable: true,
        }],
    )
    .expect("add caldav");

    let saved_toml = std::fs::read_to_string(&cfg_path).expect("read config.toml");
    assert!(!saved_toml.contains("super-secret-app-pw"));
    let reloaded = load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.calendar_sources.len(), 2);

    hub.toggle_calendar_source(&ics_id, false)
        .expect("disable ics");
    assert!(!hub.config().calendar_sources[0].enabled);
    hub.toggle_calendar_source(&ics_id, true)
        .expect("enable ics");
    hub.set_source_color(&ics_id, "#FB923C").expect("set color");
    assert_eq!(hub.config().calendar_sources[0].color_hex, "#FB923C");

    // Disable CalDAV source so sync_now only fetches our local mock ICS server.
    let caldav_id = hub.config().calendar_sources[1].id.clone();
    hub.toggle_calendar_source(&caldav_id, false)
        .expect("disable caldav");

    let now = chrono::Utc::now().timestamp();
    let report = hub.sync_now(now).expect("sync_now");
    handle.join().expect("mock join");
    assert_eq!(report.synced_sources, 1);
    assert!(
        hub.visible_events()
            .iter()
            .any(|e| e.title == "Synced Holiday")
    );

    // Toggling the source off hides its events immediately.
    hub.toggle_calendar_source(&ics_id, false)
        .expect("disable ics");
    assert!(hub.visible_events().is_empty());
}

#[test]
fn creates_event_in_context_default_calendar_with_jitsi_link_and_extra_targets() {
    use chrono::{NaiveDate, TimeZone, Utc};
    use xbabel_calendar::layout::SimpleRepeat;
    use xbabel_core::MeetingPlatform;

    let config = HubConfig {
        work_default_calendar_id: Some("src-work".into()),
        accounts: vec![
            AccountConfig {
                id: AccountId("acc-work".into()),
                display_name: "Work".into(),
                provider: ProviderKind::ExternalPlugin("caldav".into()),
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("acc-work-2".into()),
                display_name: "Work 2".into(),
                provider: ProviderKind::ExternalPlugin("caldav".into()),
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("acc-ics".into()),
                display_name: "Work ICS".into(),
                provider: ProviderKind::ExternalPlugin("ics".into()),
                context: ContextKind::Work,
            },
        ],
        calendar_sources: vec![
            CalendarSourceConfig {
                id: "src-work".into(),
                account_id: AccountId("acc-work".into()),
                kind: CalendarSourceKind::CalDav,
                context: ContextKind::Work,
                name: "Work Main".into(),
                color_hex: "#F5C542".into(),
                enabled: true,
                writable: true,
                url: String::new(),
                username: None,
            },
            CalendarSourceConfig {
                id: "src-work-2".into(),
                account_id: AccountId("acc-work-2".into()),
                kind: CalendarSourceKind::CalDav,
                context: ContextKind::Work,
                name: "Work Team".into(),
                color_hex: "#2DD4BF".into(),
                enabled: true,
                writable: true,
                url: String::new(),
                username: None,
            },
            CalendarSourceConfig {
                id: "src-ics".into(),
                account_id: AccountId("acc-ics".into()),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Work,
                name: "Read Only ICS".into(),
                color_hex: "#94A3B8".into(),
                enabled: true,
                writable: false,
                url: String::new(),
                username: None,
            },
        ],
        ..HubConfig::default()
    };

    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-ro".into(),
            title: "Holiday ICS".into(),
            start_epoch_secs: 100,
            end_epoch_secs: 200,
            read_only: true,
            source_ids: vec!["src-ics".into()],
            source_accounts: vec![AccountId("acc-ics".into())],
            ..UnifiedEvent::default()
        })
        .expect("seed read-only");

    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_context_filter(ContextFilter::Work);

    let start = Utc
        .with_ymd_and_hms(2026, 12, 2, 10, 0, 0)
        .unwrap()
        .timestamp();
    let created = hub
        .create_event_into(
            EventDraft {
                title: "Design Review".into(),
                start_epoch_secs: start,
                end_epoch_secs: start + 3600,
                location: None,
                description: None,
                repeat: SimpleRepeat::Weekly,
                meeting_link: MeetingLinkChoice::Jitsi,
                extra_target_source_ids: vec!["src-work-2".into(), "src-ics".into()],
            },
            None,
        )
        .expect("create event");

    assert_eq!(created.source_ids, vec!["src-work", "src-work-2"]);
    assert_eq!(created.meeting_links[0].platform, MeetingPlatform::Jitsi);
    assert!(hub.visible_events().iter().any(|e| e.id == created.id));

    hub.select_event("ev-ro");
    let err = hub
        .rsvp_selected_event(xbabel_core::RsvpStatus::Accepted)
        .expect_err("read-only rsvp must fail");
    assert!(err.to_string().to_lowercase().contains("read-only"));

    let _ = NaiveDate::from_ymd_opt(2026, 12, 2);
}

#[test]
fn rsvp_selected_event_dispatches_patch_to_google_calendar_source() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock gcal rsvp");
    let port = listener.local_addr().unwrap().port();
    let base_url = format!("http://127.0.0.1:{port}");
    let requests = Arc::new(Mutex::new(Vec::<String>::new()));
    let req_clone = Arc::clone(&requests);

    let srv = thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap();
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let first_line = req.lines().next().unwrap_or("").to_string();
            req_clone.lock().unwrap().push(req);

            let body = if first_line.contains("/token") {
                serde_json::json!({
                    "access_token": "ya29.mock",
                    "expires_in": 3600,
                    "token_type": "Bearer"
                })
                .to_string()
            } else {
                serde_json::json!({ "id": "g-rsvp-1", "status": "confirmed" }).to_string()
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(resp.as_bytes()).unwrap();
        }
    });

    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    let ev = UnifiedEvent {
        id: "ev-gcal-rsvp".into(),
        ical_uid: Some("uid-rsvp@google".into()),
        title: "Google Invite".into(),
        start_epoch_secs: 100_000,
        end_epoch_secs: 103_600,
        source_accounts: vec![AccountId("google-1".into())],
        source_ids: vec!["src-google-1".into()],
        remote_href: Some(format!("{base_url}/calendars/primary/events/g-rsvp-1")),
        ..UnifiedEvent::default()
    };
    store.upsert_unified_event(&ev).unwrap();

    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_google_calendar_sources(
        "Google".into(),
        Some("joe@example.com".into()),
        ContextKind::Work,
        &GoogleOAuthSecret {
            client_id: "cid".into(),
            client_secret: None,
            refresh_token: "rt".into(),
            token_endpoint: Some(format!("{base_url}/token")),
            granted_at_epoch_secs: None,
            scopes: Vec::new(),
        },
        &base_url,
        vec![GoogleCalendarInfo {
            id: "primary".into(),
            summary: "Main".into(),
            primary: true,
            writable: true,
            background_color: None,
        }],
    )
    .unwrap();

    hub.select_event("ev-gcal-rsvp");
    answer_selected_event(&mut hub, RsvpStatus::Accepted).expect("rsvp google event");

    srv.join().unwrap();
    let captured = requests.lock().unwrap();
    assert!(captured.iter().any(|r| {
        r.starts_with("PATCH ")
            && r.contains("/calendars/primary/events/g-rsvp-1")
            && r.contains("\"responseStatus\":\"accepted\"")
    }));
}

#[test]
fn paging_keeps_the_time_grid_where_it_was_scrolled() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_calendar_view(CalendarView::Week);
    let opened = hub.time_grid_opening();
    hub.step_period(1);
    hub.step_period(-1);
    hub.step_period(-1);
    assert_eq!(hub.time_grid_opening(), opened);
}

#[test]
fn switching_between_day_and_week_reopens_the_time_grid() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_calendar_view(CalendarView::Week);
    let in_week = hub.time_grid_opening();
    hub.set_calendar_view(CalendarView::Day);
    let in_day = hub.time_grid_opening();
    hub.set_calendar_view(CalendarView::Week);
    assert_ne!(in_day, in_week);
    assert_ne!(hub.time_grid_opening(), in_day);
}

#[test]
fn today_reopens_the_time_grid_even_on_the_shown_week() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_anchor_date(NaiveDate::from_ymd_opt(2026, 6, 15).unwrap());
    let before = hub.time_grid_opening();
    hub.jump_today(Local.with_ymd_and_hms(2026, 6, 15, 9, 30, 0).unwrap());
    assert_ne!(hub.time_grid_opening(), before);
}

#[test]
fn a_restarted_hub_opens_the_time_grid_fresh() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    let store = SqliteHubStore::open(&path).expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let fresh = hub.time_grid_opening();
    hub.set_calendar_view(CalendarView::Day);
    hub.jump_today(Local.with_ymd_and_hms(2026, 6, 15, 9, 30, 0).unwrap());
    drop(hub);
    let store = SqliteHubStore::open(&path).expect("reopen store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("reboot");
    assert_eq!(hub.time_grid_opening(), fresh);
}

#[test]
fn more_in_a_month_cell_opens_that_day_in_the_day_view() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_calendar_view(CalendarView::Month);
    hub.set_anchor_date(NaiveDate::from_ymd_opt(2027, 3, 1).unwrap());
    hub.open_day_from_month(NaiveDate::from_ymd_opt(2027, 3, 10).unwrap());
    assert_eq!(
        (hub.calendar_view(), hub.anchor_date()),
        (
            CalendarView::Day,
            NaiveDate::from_ymd_opt(2027, 3, 10).unwrap()
        )
    );
}
