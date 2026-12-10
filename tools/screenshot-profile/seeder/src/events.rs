//! **UnifiedEvent**s der laufenden Woche in SQLite (über `HubStore`).
//! Adressen sind erfunden (`Musterstadt`), Meeting-Links zeigen auf `example.org/.com`.

use chrono::{Datelike, Duration, Local, NaiveDate, NaiveTime, TimeZone};
use xbabel_core::domain::{MeetingLink, MeetingPlatform, RsvpStatus, UnifiedEvent};
use xbabel_store::{HubStore, SqliteHubStore};

use crate::fixtures::{CALDAV_HOME, CALDAV_WORK, DAV, ICS_HOME, account};

/// Lokale Uhrzeit `hh:mm` an `day` als Epoch-Sekunden.
pub(crate) fn local_epoch(day: NaiveDate, hh: u32, mm: u32) -> i64 {
    let time = NaiveTime::from_hms_opt(hh, mm, 0).expect("valid seed time");
    Local
        .from_local_datetime(&day.and_time(time))
        .earliest()
        .expect("seed time exists locally")
        .timestamp()
}

/// Ein Termin dieser Woche: Wochentag ab Montag (0), Zeitfenster, Quelle, Extras.
struct Slot {
    id: &'static str,
    title: &'static str,
    weekday: i64,
    start: (u32, u32),
    end: (u32, u32),
    source: &'static str,
    location: Option<&'static str>,
    link: Option<(MeetingPlatform, &'static str)>,
    rsvp: Option<RsvpStatus>,
}

const WORK: &str = "seed-cal-work";
const HOME: &str = "seed-cal-home";

const SLOTS: &[Slot] = &[
    Slot {
        id: "seed-evt-standup-mo",
        title: "Team-Standup",
        weekday: 0,
        start: (9, 0),
        end: (9, 15),
        source: WORK,
        location: None,
        link: Some((
            MeetingPlatform::Jitsi,
            "https://meet.example.org/standup-beispiel",
        )),
        rsvp: None,
    },
    Slot {
        id: "seed-evt-kunde",
        title: "Kundentermin Muster GmbH",
        weekday: 1,
        start: (14, 0),
        end: (15, 0),
        source: WORK,
        location: Some("Musterstrasse 12, 9999 Musterstadt"),
        link: None,
        rsvp: None,
    },
    Slot {
        id: "seed-evt-review",
        title: "Sprint-Review",
        weekday: 2,
        start: (10, 0),
        end: (11, 0),
        source: WORK,
        location: None,
        link: Some((
            MeetingPlatform::Jitsi,
            "https://meet.example.org/sprint-review-beispiel",
        )),
        rsvp: Some(RsvpStatus::Accepted),
    },
    Slot {
        id: "seed-evt-anna",
        title: "1:1 mit Anna",
        weekday: 2,
        start: (13, 30),
        end: (14, 0),
        source: WORK,
        location: Some("Raum Eiger"),
        link: None,
        rsvp: None,
    },
    Slot {
        id: "seed-evt-zahnarzt",
        title: "Zahnarzt",
        weekday: 2,
        start: (16, 30),
        end: (17, 15),
        source: HOME,
        location: Some("Praxis Beispiel, Beispielplatz 1, 9999 Musterstadt"),
        link: None,
        rsvp: None,
    },
    Slot {
        id: "seed-evt-planung",
        title: "Planung Q1",
        weekday: 3,
        start: (9, 0),
        end: (10, 30),
        source: WORK,
        location: Some("Raum Mönch"),
        link: None,
        rsvp: Some(RsvpStatus::NeedsAction),
    },
    Slot {
        id: "seed-evt-chor",
        title: "Chorprobe",
        weekday: 3,
        start: (19, 0),
        end: (21, 0),
        source: HOME,
        location: Some("Kirchgemeindehaus"),
        link: None,
        rsvp: None,
    },
    Slot {
        id: "seed-evt-lunch",
        title: "Mittagessen mit Ben",
        weekday: 4,
        start: (12, 0),
        end: (13, 0),
        source: WORK,
        location: Some("Kantine"),
        link: None,
        rsvp: None,
    },
    Slot {
        id: "seed-evt-retro",
        title: "Retro",
        weekday: 4,
        start: (15, 0),
        end: (16, 0),
        source: WORK,
        location: None,
        link: Some((
            MeetingPlatform::Teams,
            "https://teams.example.com/l/meetup-join/seed-retro",
        )),
        rsvp: Some(RsvpStatus::Tentative),
    },
    Slot {
        id: "seed-evt-brunch",
        title: "Brunch bei Eva",
        weekday: 6,
        start: (10, 0),
        end: (12, 30),
        source: HOME,
        location: Some("Beispielweg 5, 9999 Musterstadt"),
        link: None,
        rsvp: None,
    },
];

fn this_monday() -> NaiveDate {
    let today = Local::now().date_naive();
    today - Duration::days(i64::from(today.weekday().num_days_from_monday()))
}

fn event(slot: &Slot, monday: NaiveDate) -> UnifiedEvent {
    let day = monday + Duration::days(slot.weekday);
    let (account_id, cal) = if slot.source == WORK {
        (CALDAV_WORK, "work")
    } else {
        (CALDAV_HOME, "home")
    };
    UnifiedEvent {
        id: slot.id.into(),
        ical_uid: Some(format!("{}@example.com", slot.id)),
        title: slot.title.into(),
        start_epoch_secs: local_epoch(day, slot.start.0, slot.start.1),
        end_epoch_secs: local_epoch(day, slot.end.0, slot.end.1),
        description: Some("Fiktiver Termin für das Screenshot-Profil.".into()),
        location: slot.location.map(Into::into),
        source_accounts: vec![account(account_id)],
        source_ids: vec![slot.source.into()],
        read_only: false,
        rsvp_status: slot.rsvp,
        remote_href: Some(format!("{DAV}/caldav/{cal}/{}.ics", slot.id)),
        etag: Some("\"1\"".into()),
        meeting_links: slot
            .link
            .map(|(platform, url)| {
                vec![MeetingLink {
                    platform,
                    url: url.into(),
                }]
            })
            .unwrap_or_default(),
        ..Default::default()
    }
}

/// Read-only und ganztägig: aus dem ICS-Feed «Abfallkalender».
fn paper_collection(monday: NaiveDate) -> UnifiedEvent {
    let day = monday + Duration::days(3);
    let next = day + Duration::days(1);
    UnifiedEvent {
        id: "seed-evt-papier".into(),
        ical_uid: Some("seed-evt-papier@example.org".into()),
        title: "Papiersammlung".into(),
        start_epoch_secs: local_epoch(day, 0, 0),
        end_epoch_secs: local_epoch(next, 0, 0),
        all_day_date: Some(day.format("%Y-%m-%d").to_string()),
        all_day_end_date: Some(next.format("%Y-%m-%d").to_string()),
        description: Some("Bündel bis 7 Uhr an den Strassenrand.".into()),
        source_accounts: vec![account(ICS_HOME)],
        source_ids: vec!["seed-cal-ics".into()],
        read_only: true,
        ..Default::default()
    }
}

pub(crate) fn seed_events(store: &mut SqliteHubStore) -> Result<(), String> {
    let monday = this_monday();
    let mut events: Vec<_> = SLOTS.iter().map(|slot| event(slot, monday)).collect();
    events.push(paper_collection(monday));
    store
        .upsert_unified_events(&events)
        .map_err(|e| format!("events: {e}"))
}
