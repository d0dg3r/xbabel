//! **UnifiedEvent**s der laufenden Woche in SQLite (über `HubStore`).
//! Adressen sind erfunden (`Musterstadt` / `Sampletown`), Meeting-Links zeigen auf
//! `example.org/.com`; der Teams-Link hat den echten Host, weil der **Hub** ihn sonst nicht als
//! Meeting erkennt (die Jail hat kein Netz).
//!
//! Dieselben Termine liegen als iCalendar unter `dav/`: Der Abgleich beim Start übernimmt, was
//! der Server sagt, und ein leerer Kalender dort löscht die Termine in SQLite.

use std::path::Path;

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveTime, TimeZone};
use xbabel_calendar::ics::render_vevent_ics;
use xbabel_core::domain::{MeetingLink, MeetingPlatform, RsvpStatus, UnifiedEvent};
use xbabel_store::{HubStore, SqliteHubStore};

use crate::config::{USER, WASTE_FEED};
use crate::fixtures::{CALDAV_HOME, CALDAV_WORK, DAV, ICS_HOME, account};
use crate::language::{SeedLanguage, Tr, tr};

/// Lokale Uhrzeit `hh:mm` an `day` als Epoch-Sekunden.
pub(crate) fn local_epoch(day: NaiveDate, hh: u32, mm: u32) -> i64 {
    let time = NaiveTime::from_hms_opt(hh, mm, 0).expect("valid seed time");
    Local
        .from_local_datetime(&day.and_time(time))
        .earliest()
        .expect("seed time exists locally")
        .timestamp()
}

/// Das Meeting, dem **Today** beitreten lässt. Es liegt immer heute und bald, nicht am Tag seines
/// Slots: Sonst hinge das Bild davon ab, an welchem Wochentag jemand es aufnimmt.
const NEXT_MEETING: &str = "seed-evt-retro";

/// Die nächste halbe Stunde, die mindestens zehn Minuten weg ist; spät am Abend 23:00.
fn next_meeting(now: DateTime<Local>) -> (i64, i64) {
    const HALF_HOUR: i64 = 1800;
    let soon = now.timestamp() + 600;
    let start = (soon + HALF_HOUR - 1) / HALF_HOUR * HALF_HOUR;
    let start = start.min(local_epoch(now.date_naive(), 23, 0));
    (start, start + HALF_HOUR)
}

/// Ein Termin dieser Woche: Wochentag ab Montag (0), Zeitfenster, Quelle, Extras.
struct Slot {
    id: &'static str,
    title: Tr,
    weekday: i64,
    start: (u32, u32),
    end: (u32, u32),
    source: &'static str,
    location: Option<Tr>,
    link: Option<(MeetingPlatform, Tr)>,
    rsvp: Option<RsvpStatus>,
}

const WORK: &str = "seed-cal-work";
const HOME: &str = "seed-cal-home";

const SLOTS: &[Slot] = &[
    Slot {
        id: "seed-evt-standup-mo",
        title: tr("Team-Standup", "Team stand-up"),
        weekday: 0,
        start: (9, 0),
        end: (9, 15),
        source: WORK,
        location: None,
        link: Some((
            MeetingPlatform::Jitsi,
            tr(
                "https://jitsi.example.org/standup-beispiel",
                "https://jitsi.example.org/standup-example",
            ),
        )),
        rsvp: None,
    },
    Slot {
        id: "seed-evt-kunde",
        title: tr("Kundentermin Muster GmbH", "Client meeting Sample Ltd"),
        weekday: 1,
        start: (14, 0),
        end: (15, 0),
        source: WORK,
        location: Some(tr(
            "Musterstrasse 12, 9999 Musterstadt",
            "12 Sample Street, 9999 Sampletown",
        )),
        link: None,
        rsvp: None,
    },
    Slot {
        id: "seed-evt-review",
        title: tr("Sprint-Review", "Sprint review"),
        weekday: 2,
        start: (10, 0),
        end: (11, 0),
        source: WORK,
        location: None,
        link: Some((
            MeetingPlatform::Jitsi,
            tr(
                "https://jitsi.example.org/sprint-review-beispiel",
                "https://jitsi.example.org/sprint-review-example",
            ),
        )),
        rsvp: Some(RsvpStatus::Accepted),
    },
    Slot {
        id: "seed-evt-anna",
        title: tr("1:1 mit Anna", "1:1 with Anna"),
        weekday: 2,
        start: (13, 30),
        end: (14, 0),
        source: WORK,
        location: Some(tr("Raum Eiger", "Room Eiger")),
        link: None,
        rsvp: None,
    },
    Slot {
        id: "seed-evt-zahnarzt",
        title: tr("Zahnarzt", "Dentist"),
        weekday: 2,
        start: (16, 30),
        end: (17, 15),
        source: HOME,
        location: Some(tr(
            "Praxis Beispiel, Beispielplatz 1, 9999 Musterstadt",
            "Example Dental, 1 Example Square, 9999 Sampletown",
        )),
        link: None,
        rsvp: None,
    },
    Slot {
        id: "seed-evt-planung",
        title: tr("Planung Q1", "Q1 planning"),
        weekday: 3,
        start: (9, 0),
        end: (10, 30),
        source: WORK,
        location: Some(tr("Raum Mönch", "Room Moench")),
        link: None,
        rsvp: Some(RsvpStatus::NeedsAction),
    },
    Slot {
        id: "seed-evt-chor",
        title: tr("Chorprobe", "Choir rehearsal"),
        weekday: 3,
        start: (19, 0),
        end: (21, 0),
        source: HOME,
        location: Some(tr("Kirchgemeindehaus", "Parish hall")),
        link: None,
        rsvp: None,
    },
    Slot {
        id: "seed-evt-lunch",
        title: tr("Mittagessen mit Ben", "Lunch with Ben"),
        weekday: 4,
        start: (12, 0),
        end: (13, 0),
        source: WORK,
        location: Some(tr("Kantine", "Canteen")),
        link: None,
        rsvp: None,
    },
    Slot {
        id: NEXT_MEETING,
        title: tr("Retro", "Retro"),
        weekday: 4,
        start: (15, 0),
        end: (16, 0),
        source: WORK,
        location: None,
        link: Some((
            MeetingPlatform::Teams,
            tr(
                "https://teams.microsoft.com/l/meetup-join/seed-retro",
                "https://teams.microsoft.com/l/meetup-join/seed-retro",
            ),
        )),
        rsvp: Some(RsvpStatus::Tentative),
    },
    Slot {
        id: "seed-evt-brunch",
        title: tr("Brunch bei Eva", "Brunch at Eva's"),
        weekday: 6,
        start: (10, 0),
        end: (12, 30),
        source: HOME,
        location: Some(tr(
            "Beispielweg 5, 9999 Musterstadt",
            "5 Example Way, 9999 Sampletown",
        )),
        link: None,
        rsvp: None,
    },
];

fn this_monday() -> NaiveDate {
    let today = Local::now().date_naive();
    today - Duration::days(i64::from(today.weekday().num_days_from_monday()))
}

fn event(slot: &Slot, monday: NaiveDate, language: SeedLanguage) -> UnifiedEvent {
    let day = monday + Duration::days(slot.weekday);
    let (start, end) = if slot.id == NEXT_MEETING {
        next_meeting(Local::now())
    } else {
        (
            local_epoch(day, slot.start.0, slot.start.1),
            local_epoch(day, slot.end.0, slot.end.1),
        )
    };
    let (account_id, cal) = if slot.source == WORK {
        (CALDAV_WORK, "work")
    } else {
        (CALDAV_HOME, "home")
    };
    UnifiedEvent {
        id: slot.id.into(),
        ical_uid: Some(format!("{}@example.com", slot.id)),
        title: slot.title.get(language).into(),
        start_epoch_secs: start,
        end_epoch_secs: end,
        description: Some(
            tr(
                "Fiktiver Termin für das Screenshot-Profil.",
                "Made-up event for the screenshot profile.",
            )
            .get(language)
            .into(),
        ),
        location: slot.location.map(|l| l.get(language).into()),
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
                    url: url.get(language).into(),
                }]
            })
            .unwrap_or_default(),
        ..Default::default()
    }
}

/// Read-only und ganztägig: aus dem ICS-Feed «Abfallkalender» / «Waste collection».
fn paper_collection(monday: NaiveDate, language: SeedLanguage) -> UnifiedEvent {
    let day = monday + Duration::days(3);
    let next = day + Duration::days(1);
    UnifiedEvent {
        id: "seed-evt-papier".into(),
        ical_uid: Some("seed-evt-papier@example.org".into()),
        title: tr("Papiersammlung", "Paper collection")
            .get(language)
            .into(),
        // Ganztägig heisst Mitternacht UTC, wie der Abgleich es aus dem Feed liest.
        start_epoch_secs: day.and_time(NaiveTime::MIN).and_utc().timestamp(),
        end_epoch_secs: next.and_time(NaiveTime::MIN).and_utc().timestamp(),
        all_day_date: Some(day.format("%Y-%m-%d").to_string()),
        all_day_end_date: Some(next.format("%Y-%m-%d").to_string()),
        description: Some(
            tr(
                "Bündel bis 7 Uhr an den Strassenrand.",
                "Bundles out at the kerb by 7 am.",
            )
            .get(language)
            .into(),
        ),
        source_accounts: vec![account(ICS_HOME)],
        source_ids: vec!["seed-cal-ics".into()],
        read_only: true,
        ..Default::default()
    }
}

pub(crate) fn seed_events(
    store: &mut SqliteHubStore,
    dav_root: &Path,
    language: SeedLanguage,
) -> Result<(), String> {
    let monday = this_monday();
    let mut events: Vec<_> = SLOTS
        .iter()
        .map(|slot| event(slot, monday, language))
        .collect();
    for event in &events {
        write_caldav_event(dav_root, event, language)?;
    }
    let paper = paper_collection(monday, language);
    write_waste_feed(dav_root, &paper, language)?;
    events.push(paper);
    store
        .upsert_unified_events(&events)
        .map_err(|e| format!("events: {e}"))
}

/// `event` als Datei unter dem Pfad seines `remote_href`, wie `lib/fake_dav.py` sie ausliefert.
fn write_caldav_event(
    dav_root: &Path,
    event: &UnifiedEvent,
    language: SeedLanguage,
) -> Result<(), String> {
    let path = event
        .remote_href
        .as_deref()
        .and_then(|href| href.strip_prefix(DAV))
        .ok_or_else(|| format!("{}: no address on the fake server", event.id))?;
    let mut ics = render_vevent_ics(
        event.ical_uid.as_deref().unwrap_or(&event.id),
        &event.title,
        event.start_epoch_secs,
        event.end_epoch_secs,
        event.description.as_deref(),
        event.location.as_deref(),
        event.rsvp_status.map(|_| USER.get(language)),
        event.rsvp_status,
        None,
        None,
    );
    if let Some(link) = event.meeting_links.first() {
        let url = format!("URL:{}\r\nEND:VEVENT", link.url);
        ics = ics.replace("END:VEVENT", &url);
    }
    write_dav_file(&dav_root.join(path.trim_start_matches('/')), &ics)
}

/// Der ganztägige Termin des ICS-Feeds.
fn write_waste_feed(
    dav_root: &Path,
    event: &UnifiedEvent,
    language: SeedLanguage,
) -> Result<(), String> {
    let day = |date: &Option<String>| date.as_deref().unwrap_or_default().replace('-', "");
    let ics = [
        "BEGIN:VCALENDAR".into(),
        "VERSION:2.0".into(),
        "PRODID:-//seed//fake//EN".into(),
        "BEGIN:VEVENT".into(),
        format!("UID:{}", event.ical_uid.as_deref().unwrap_or(&event.id)),
        format!("DTSTART;VALUE=DATE:{}", day(&event.all_day_date)),
        format!("DTEND;VALUE=DATE:{}", day(&event.all_day_end_date)),
        format!("SUMMARY:{}", event.title),
        format!(
            "DESCRIPTION:{}",
            event.description.as_deref().unwrap_or_default()
        ),
        "END:VEVENT".into(),
        "END:VCALENDAR".into(),
        String::new(),
    ]
    .join("\r\n");
    let name = format!("{}.ics", WASTE_FEED.get(language));
    write_dav_file(&dav_root.join("ics").join(name), &ics)
}

fn write_dav_file(path: &Path, text: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("dav dir: {e}"))?;
    }
    std::fs::write(path, text).map_err(|e| format!("write {}: {e}", path.display()))
}
