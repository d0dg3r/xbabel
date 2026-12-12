use chrono::{TimeZone, Utc};
use xbabel_calendar::caldav::{CalDavEventWrite, caldav_write_target};
use xbabel_calendar::ics::{parse_ics_events, render_vevent_ics, split_series_occurrence};
use xbabel_core::{AccountId, CalendarSourceKind, MeetingPlatform, RsvpStatus};

#[test]
fn parses_timed_and_all_day_ics_events_with_line_unfolding_and_smart_join() {
    let ics = "\
BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:arch-sync@xbabel\r\n\
SUMMARY:Arch Sync\r\n\
DTSTART:20261201T090000Z\r\n\
DTEND:20261201T100000Z\r\n\
LOCATION:https://meet.jit.si/xbabel-arch\r\n\
DESCRIPTION:Join call at https://meet.google.com/abc-\r\n defg-hij\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
UID:holiday@xbabel\r\n\
SUMMARY:Company Holiday\r\n\
DTSTART;VALUE=DATE:20261201\r\n\
DTEND;VALUE=DATE:20261202\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

    let window_start = Utc
        .with_ymd_and_hms(2026, 11, 1, 0, 0, 0)
        .unwrap()
        .timestamp();
    let window_end = Utc
        .with_ymd_and_hms(2027, 1, 1, 0, 0, 0)
        .unwrap()
        .timestamp();

    let records = parse_ics_events(
        ics,
        &AccountId("nextcloud".into()),
        "src-nc",
        CalendarSourceKind::CalDav,
        false,
        None,
        None,
        None,
        window_start,
        window_end,
    );

    assert_eq!(records.len(), 2);

    let timed = &records[0];
    assert_eq!(timed.ical_uid.as_deref(), Some("arch-sync@xbabel"));
    assert_eq!(timed.title, "Arch Sync");
    assert_eq!(
        timed.start_epoch_secs,
        Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0)
            .unwrap()
            .timestamp()
    );
    assert_eq!(
        timed.end_epoch_secs,
        Utc.with_ymd_and_hms(2026, 12, 1, 10, 0, 0)
            .unwrap()
            .timestamp()
    );
    assert_eq!(timed.all_day_date, None);
    assert!(
        timed
            .raw_urls
            .iter()
            .any(|u| u.contains("meet.jit.si/xbabel-arch"))
    );
    assert!(
        timed
            .raw_urls
            .iter()
            .any(|u| u.contains("meet.google.com/abc-defg-hij"))
    );

    let all_day = &records[1];
    assert_eq!(all_day.title, "Company Holiday");
    assert_eq!(all_day.all_day_date.as_deref(), Some("2026-12-01"));
    assert_eq!(all_day.all_day_end_date.as_deref(), Some("2026-12-02"));

    let merged = xbabel_calendar::merge_calendar_events(records);
    let arch_merged = merged
        .iter()
        .find(|ev| ev.ical_uid.as_deref() == Some("arch-sync@xbabel"))
        .expect("arch sync merged");
    assert_eq!(
        arch_merged.meeting_links[0].platform,
        MeetingPlatform::Jitsi
    );
    assert_eq!(
        arch_merged.meeting_links[1].platform,
        MeetingPlatform::GoogleMeet
    );
}

#[test]
fn expands_daily_weekly_and_monthly_rrules_within_sync_window() {
    let ics = "\
BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
BEGIN:VEVENT\r\n\
UID:weekly@xbabel\r\n\
SUMMARY:Weekly Standup\r\n\
DTSTART:20261201T090000Z\r\n\
DTEND:20261201T093000Z\r\n\
RRULE:FREQ=WEEKLY;INTERVAL=1;COUNT=4\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
UID:daily@xbabel\r\n\
SUMMARY:Daily Check\r\n\
DTSTART:20261201T080000Z\r\n\
DTEND:20261201T081500Z\r\n\
RRULE:FREQ=DAILY;UNTIL=20261203T235959Z\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
UID:monthly@xbabel\r\n\
SUMMARY:Monthly Retro\r\n\
DTSTART:20261205T140000Z\r\n\
DTEND:20261205T150000Z\r\n\
RRULE:FREQ=MONTHLY;COUNT=2\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

    let window_start = Utc
        .with_ymd_and_hms(2026, 12, 1, 0, 0, 0)
        .unwrap()
        .timestamp();
    let window_end = Utc
        .with_ymd_and_hms(2027, 1, 20, 0, 0, 0)
        .unwrap()
        .timestamp();

    let records = parse_ics_events(
        ics,
        &AccountId("work".into()),
        "src-work",
        CalendarSourceKind::CalDav,
        false,
        None,
        None,
        None,
        window_start,
        window_end,
    );

    let weekly: Vec<_> = records
        .iter()
        .filter(|r| r.title == "Weekly Standup")
        .collect();
    let daily: Vec<_> = records
        .iter()
        .filter(|r| r.title == "Daily Check")
        .collect();
    let monthly: Vec<_> = records
        .iter()
        .filter(|r| r.title == "Monthly Retro")
        .collect();

    assert_eq!(weekly.len(), 4);
    assert_eq!(daily.len(), 3);
    assert_eq!(monthly.len(), 2);
    assert_ne!(weekly[0].source_id, weekly[1].source_id);
}

#[test]
fn single_occurrence_edit_emits_recurrence_id_on_its_own_href() {
    let original = Utc
        .with_ymd_and_hms(2026, 12, 2, 14, 0, 0)
        .unwrap()
        .timestamp();
    let (uid, recurrence_id) = split_series_occurrence(&format!("series@xbabel#{original}"));
    assert_eq!(uid, "series@xbabel");
    assert_eq!(recurrence_id, Some(original));

    let ics = render_vevent_ics(
        &uid,
        "Standup moved",
        original + 3600,
        original + 7200,
        None,
        None,
        None,
        None,
        None,
        recurrence_id,
    );
    assert!(ics.contains("UID:series@xbabel"));
    assert!(ics.contains("RECURRENCE-ID:20261202T140000Z"));
    assert!(!ics.contains("RRULE"));

    let target = caldav_write_target(
        "https://cal.example/work/",
        &CalDavEventWrite {
            uid,
            title: "Standup moved".into(),
            start_epoch_secs: original + 3600,
            end_epoch_secs: original + 7200,
            remote_href: Some("https://cal.example/work/master.ics".into()),
            recurrence_id_epoch_secs: recurrence_id,
            ..CalDavEventWrite::default()
        },
    )
    .expect("target");
    assert_eq!(
        target,
        format!("https://cal.example/work/series-xbabel-{original}.ics")
    );
    assert_ne!(target, "https://cal.example/work/master.ics");
}

const TWO_ATTENDEES: &str = "BEGIN:VCALENDAR\r\n\
BEGIN:VEVENT\r\n\
UID:review@example.com\r\n\
SUMMARY:Review\r\n\
DTSTART:20261215T100000Z\r\n\
DTEND:20261215T110000Z\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:other@example.com\r\n\
ATTENDEE;PARTSTAT=TENTATIVE:mailto:owner@example.com\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

#[test]
fn the_rsvp_status_is_the_partstat_of_the_owners_attendee() {
    let records = parse_ics_events(
        TWO_ATTENDEES,
        &AccountId("nextcloud".into()),
        "src-nc",
        CalendarSourceKind::CalDav,
        false,
        None,
        None,
        Some("owner@example.com"),
        1_790_000_000,
        1_800_000_000,
    );

    assert_eq!(records[0].rsvp_status, Some(RsvpStatus::Tentative));
}

#[test]
fn the_rsvp_status_is_none_when_no_attendee_is_the_owner() {
    let records = parse_ics_events(
        TWO_ATTENDEES,
        &AccountId("nextcloud".into()),
        "src-nc",
        CalendarSourceKind::CalDav,
        false,
        None,
        None,
        Some("alias@example.com"),
        1_790_000_000,
        1_800_000_000,
    );

    assert_eq!(records[0].rsvp_status, None);
}

const ORGANIZED: &str = "BEGIN:VCALENDAR\r\n\
BEGIN:VEVENT\r\n\
UID:planning@example.com\r\n\
SUMMARY:Planung\r\n\
DTSTART:20261215T090000Z\r\n\
DTEND:20261215T093000Z\r\n\
ORGANIZER;CN=Ada;SENT-BY=\"mailto:assistant@example.com\":MAILTO:Organizer@example.com\r\n\
ATTENDEE;PARTSTAT=ACCEPTED:mailto:bob@example.com\r\n\
ATTENDEE;CN=Owner;PARTSTAT=NEEDS-ACTION:mailto:Owner@example.com\r\n\
BEGIN:VALARM\r\n\
ACTION:EMAIL\r\n\
ATTENDEE:mailto:alarm@example.com\r\n\
END:VALARM\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

fn parse_organized() -> Vec<xbabel_calendar::SourceEventRecord> {
    parse_ics_events(
        ORGANIZED,
        &AccountId("nextcloud".into()),
        "src-nc",
        CalendarSourceKind::CalDav,
        false,
        None,
        None,
        None,
        1_790_000_000,
        1_800_000_000,
    )
}

#[test]
fn a_parsed_event_carries_its_organizer_address_without_mailto() {
    assert_eq!(
        parse_organized()[0].organizer_address.as_deref(),
        Some("Organizer@example.com")
    );
}

#[test]
fn a_parsed_event_lists_its_attendee_addresses_but_not_an_email_alarm_recipient() {
    assert_eq!(
        parse_organized()[0].attendee_addresses,
        vec![
            "bob@example.com".to_string(),
            "Owner@example.com".to_string()
        ]
    );
}
