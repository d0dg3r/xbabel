use xbabel_core::{AccountId, ContextKind, MeetingLink, MeetingPlatform, RsvpStatus, UnifiedEvent};
use xbabel_stage::reminders::{
    DueReminder, PRE_JOIN_LEAD_SECS, QuietHoursWindow, ReminderScheduler,
};

fn sample_event(id: &str, start_epoch_secs: i64, rsvp: Option<RsvpStatus>) -> UnifiedEvent {
    UnifiedEvent {
        id: id.to_string(),
        title: format!("Standup {id}"),
        start_epoch_secs,
        end_epoch_secs: start_epoch_secs + 1800,
        source_accounts: vec![AccountId("cal:1".to_string())],
        rsvp_status: rsvp,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: format!("https://meet.jit.si/{id}"),
        }],
        ..UnifiedEvent::default()
    }
}

#[test]
fn triggers_reminder_within_5_minute_window_once_per_event() {
    assert_eq!(PRE_JOIN_LEAD_SECS, 300);
    let mut scheduler = ReminderScheduler::new(PRE_JOIN_LEAD_SECS);
    let quiet = QuietHoursWindow {
        enabled: false,
        active_start_hour: 7,
        active_end_hour: 19,
    };

    let meeting = sample_event("m1", 10_000, Some(RsvpStatus::Accepted));
    let declined = sample_event("m-declined", 10_000, Some(RsvpStatus::Declined));
    let events = [
        (meeting.clone(), ContextKind::Work),
        (declined, ContextKind::Work),
    ];

    // 6 minutes early -> nothing due yet.
    assert!(scheduler.poll(&events, 9_640, 10, quiet).is_empty());

    // 4 minutes early -> due once, declined excluded.
    let due: Vec<DueReminder> = scheduler.poll(&events, 9_760, 10, quiet);
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].event_id, "m1");
    assert_eq!(due[0].seconds_until_start, 240);
    assert_eq!(
        due[0].primary_link.as_ref().map(|l| l.platform),
        Some(MeetingPlatform::Jitsi)
    );

    // Polling again inside window must not re-fire the same event.
    assert!(scheduler.poll(&events, 9_820, 10, quiet).is_empty());

    // After dismissal, a new occurrence window or different event id fires normally.
    scheduler.dismiss(&meeting);
    assert!(scheduler.poll(&events, 9_900, 10, quiet).is_empty());
}

#[test]
fn suppresses_work_reminders_outside_quiet_hours_while_allowing_personal() {
    let mut scheduler = ReminderScheduler::new(PRE_JOIN_LEAD_SECS);
    let quiet = QuietHoursWindow {
        enabled: true,
        active_start_hour: 8,
        active_end_hour: 18,
    };

    let work_ev = sample_event("work-1", 50_000, None);
    let personal_ev = sample_event("pers-1", 50_000, None);
    let events = [
        (work_ev.clone(), ContextKind::Work),
        (personal_ev.clone(), ContextKind::Personal),
    ];

    // At 21:00 (outside 08..18), only Personal fires; Work is suppressed.
    let evening_due = scheduler.poll(&events, 49_800, 21, quiet);
    assert_eq!(evening_due.len(), 1);
    assert_eq!(evening_due[0].event_id, "pers-1");

    // Next morning at 08:00 (inside 08..18), Work fires cleanly.
    let morning_due = scheduler.poll(&[(work_ev, ContextKind::Work)], 49_850, 8, quiet);
    assert_eq!(morning_due.len(), 1);
    assert_eq!(morning_due[0].event_id, "work-1");
}

#[test]
fn suppresses_personal_reminders_outside_personal_quiet_hours() {
    let mut scheduler = ReminderScheduler::new(PRE_JOIN_LEAD_SECS);
    let work_quiet = QuietHoursWindow {
        enabled: false,
        active_start_hour: 8,
        active_end_hour: 18,
    };
    let personal_quiet = QuietHoursWindow {
        enabled: true,
        active_start_hour: 9,
        active_end_hour: 21,
    };

    let pers_ev = sample_event("pers-q1", 60_000, None);
    let events = [(pers_ev, ContextKind::Personal)];

    assert!(
        scheduler
            .poll_with_quiet_hours(&events, 59_800, 22, work_quiet, personal_quiet)
            .is_empty()
    );
    let due = scheduler.poll_with_quiet_hours(&events, 59_850, 12, work_quiet, personal_quiet);
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].event_id, "pers-q1");
}
