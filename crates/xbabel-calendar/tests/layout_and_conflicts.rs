use xbabel_calendar::ics::{parse_ics_events, render_vevent_ics};
use xbabel_calendar::layout::{
    SimpleRepeat, conflicting_events, generate_jitsi_room_url, layout_day_events,
};
use xbabel_core::{
    AccountId, CalendarSourceKind, MeetingPlatform, UnifiedEvent, detect_meeting_platform,
};

fn timed_event(id: &str, title: &str, start: i64, end: i64) -> UnifiedEvent {
    UnifiedEvent {
        id: id.into(),
        title: title.into(),
        start_epoch_secs: start,
        end_epoch_secs: end,
        ..UnifiedEvent::default()
    }
}

#[test]
fn assigns_non_overlapping_columns_for_concurrent_events() {
    // 09:00..10:00, 09:30..10:30, 10:00..11:00
    let a = timed_event("a", "A", 9 * 3600, 10 * 3600);
    let b = timed_event("b", "B", 9 * 3600 + 1800, 10 * 3600 + 1800);
    let c = timed_event("c", "C", 10 * 3600, 11 * 3600);

    let positioned = layout_day_events(&[&a, &b, &c]);
    assert_eq!(positioned.len(), 3);
    assert_eq!(positioned[0].event.id, "a");
    assert_eq!(positioned[0].column, 0);
    assert_eq!(positioned[0].column_count, 2);

    assert_eq!(positioned[1].event.id, "b");
    assert_eq!(positioned[1].column, 1);
    assert_eq!(positioned[1].column_count, 2);

    // C starts right when A ends -> reuses column 0, still overlaps B -> column_count = 2.
    assert_eq!(positioned[2].event.id, "c");
    assert_eq!(positioned[2].column, 0);
    assert_eq!(positioned[2].column_count, 2);
}

#[test]
fn detects_conflicts_for_selected_event_excluding_all_day() {
    let target = timed_event("t", "Target", 9 * 3600, 10 * 3600);
    let overlap = timed_event("o", "Overlap", 9 * 3600 + 1800, 10 * 3600 + 1800);
    let back_to_back = timed_event("b2b", "Next", 10 * 3600, 11 * 3600);
    let all_day = UnifiedEvent {
        id: "ad".into(),
        title: "Holiday".into(),
        start_epoch_secs: 0,
        end_epoch_secs: 86_400,
        all_day_date: Some("2026-12-01".into()),
        all_day_end_date: Some("2026-12-02".into()),
        ..UnifiedEvent::default()
    };

    let conflicts = conflicting_events(&target, &[&target, &overlap, &back_to_back, &all_day]);
    assert_eq!(conflicts.len(), 1);
    assert_eq!(conflicts[0].id, "o");
}

#[test]
fn generates_clean_jitsi_room_url_from_configured_base_url() {
    let url = generate_jitsi_room_url("https://jitsi.example.lan/", "Sprint Review!", 42);
    assert!(url.starts_with("https://jitsi.example.lan/xbabel-sprint-review-"));
    assert_eq!(detect_meeting_platform(&url), Some(MeetingPlatform::Jitsi));
}

#[test]
fn simple_repeat_renders_rrule_and_round_trips_through_ics_parser() {
    assert_eq!(SimpleRepeat::None.to_rrule(), None);
    assert_eq!(SimpleRepeat::Daily.to_rrule(), Some("FREQ=DAILY"));
    assert_eq!(SimpleRepeat::Weekly.to_rrule(), Some("FREQ=WEEKLY"));
    assert_eq!(SimpleRepeat::Monthly.to_rrule(), Some("FREQ=MONTHLY"));

    let ics = render_vevent_ics(
        "uid-repeat-1",
        "Weekly Sync",
        1_764_583_200,
        1_764_586_800,
        None,
        None,
        None,
        None,
        SimpleRepeat::Weekly.to_rrule(),
        None,
    );
    assert!(ics.contains("RRULE:FREQ=WEEKLY"));

    let parsed = parse_ics_events(
        &ics,
        &AccountId("work".into()),
        "src-work",
        CalendarSourceKind::CalDav,
        false,
        None,
        None,
        None,
        1_764_500_000,
        1_766_500_000,
    );
    assert!(parsed.len() >= 3);
}
