//! Seed in ein temporäres Profil und über die echte Store-API zurücklesen.
//! Die erwarteten Namen stehen in `tools/screenshot-profile/README.md` («What is seeded»).

use tempfile::TempDir;
use xbabel_core::domain::ContextKind;
use xbabel_core::{InMemorySecretStore, SecretStore};
use xbabel_screenshot_seeder::{SeedProfile, seed};
use xbabel_store::{
    AvatarCache, AvatarLookup, DraftStore, HubStore, NewsStore, SqliteHubStore, load_config,
};

struct Seeded {
    _dir: TempDir,
    profile: SeedProfile,
    secrets: InMemorySecretStore,
}

fn seeded() -> Seeded {
    let dir = tempfile::tempdir().expect("temp profile");
    let assets = dir.path().join("assets");
    let avatars = assets.join("avatars");
    std::fs::create_dir_all(&avatars).expect("avatar dir");
    for slug in ["anna", "ben", "clara", "eva", "felix", "greta"] {
        std::fs::write(avatars.join(format!("{slug}.png")), b"png").expect("avatar");
    }
    let profile = SeedProfile::under(&dir.path().join("profile"));
    let mut secrets = InMemorySecretStore::default();
    seed(&profile, &mut secrets, &assets).expect("seed");
    Seeded {
        _dir: dir,
        profile,
        secrets,
    }
}

#[test]
fn seed_writes_the_readme_accounts() {
    let seeded = seeded();
    let config = load_config(&seeded.profile.config_file).expect("config");
    let names: Vec<_> = config
        .accounts
        .iter()
        .map(|a| a.display_name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "Beispiel AG",
            "Matrix privat",
            "Kontakte Arbeit",
            "Kontakte privat",
            "Kalender Arbeit",
            "Kalender privat",
            "Abfallkalender",
            "Bürotelefon",
        ]
    );
}

#[test]
fn seed_serves_the_readme_persons_from_the_fake_carddav() {
    let seeded = seeded();
    let mut names = Vec::new();
    for book in ["work", "home"] {
        let dir = seeded.profile.root.join("dav/carddav").join(book);
        for entry in std::fs::read_dir(dir).expect("address book") {
            let vcard = std::fs::read_to_string(entry.expect("vcard").path()).expect("read");
            let name = vcard
                .lines()
                .find_map(|l| l.strip_prefix("FN:"))
                .expect("FN");
            names.push(name.to_string());
        }
    }
    names.sort();
    assert_eq!(
        names,
        [
            "Anna Beispiel",
            "Ben Muster",
            "Clara Exempel",
            "David Probst",
            "Eva Fiktiv",
            "Felix Platzhalter",
            "Greta Muster",
        ]
    );
}

fn store(seeded: &Seeded) -> SqliteHubStore {
    SqliteHubStore::open(&seeded.profile.sqlite_db).expect("open seeded store")
}

#[test]
fn seed_keeps_hanna_demo_as_a_local_person_save() {
    let seeded = seeded();
    let people = store(&seeded).list_local_people().expect("local people");
    let names: Vec<_> = people.iter().map(|p| p.display_name.as_str()).collect();
    assert_eq!(names, ["Hanna Demo"]);
}

#[test]
fn seed_caches_an_avatar_for_every_person_but_david() {
    let seeded = seeded();
    let cache = AvatarCache::new(seeded.profile.avatar_dir.clone());
    let hit = |email: &str| {
        matches!(
            cache.lookup(
                &format!("person:email:{email}"),
                std::time::SystemTime::now()
            ),
            AvatarLookup::Hit(_)
        )
    };
    assert!(hit("anna.beispiel@example.com"));
    assert!(hit("greta.muster@example.org"));
    assert!(!hit("david.probst@example.com"));
}

#[test]
fn seed_writes_the_readme_calendar_sources() {
    let seeded = seeded();
    let config = load_config(&seeded.profile.config_file).expect("config");
    let sources: Vec<_> = config
        .calendar_sources
        .iter()
        .map(|s| (s.name.as_str(), s.color_hex.as_str(), s.writable))
        .collect();
    assert_eq!(
        sources,
        [
            ("Arbeit", "#4F8BE8", true),
            ("Privat", "#3FB37F", true),
            ("Abfallkalender", "#D4A84B", false),
        ]
    );
}

#[test]
fn seed_writes_the_readme_speed_dials() {
    let seeded = seeded();
    let config = load_config(&seeded.profile.config_file).expect("config");
    let dials: Vec<_> = config
        .speed_dials
        .iter()
        .map(|d| (d.label.as_str(), d.target.as_str()))
        .collect();
    assert_eq!(
        dials,
        [
            ("Anna Beispiel", "+41 79 000 00 01"),
            ("Empfang", "+41 79 000 00 00"),
        ]
    );
}

#[test]
fn seed_writes_the_readme_unified_events() {
    let seeded = seeded();
    let mut titles: Vec<_> = store(&seeded)
        .list_events_in_range(i64::MIN / 2, i64::MAX / 2)
        .expect("events")
        .into_iter()
        .map(|e| e.title)
        .collect();
    titles.sort();
    assert_eq!(
        titles,
        [
            "1:1 mit Anna",
            "Brunch bei Eva",
            "Chorprobe",
            "Kundentermin Muster GmbH",
            "Mittagessen mit Ben",
            "Papiersammlung",
            "Planung Q1",
            "Retro",
            "Sprint-Review",
            "Team-Standup",
            "Zahnarzt",
        ]
    );
}

#[test]
fn seed_writes_the_readme_conversations() {
    let seeded = seeded();
    let mut titles: Vec<_> = store(&seeded)
        .list_conversations()
        .expect("conversations")
        .into_iter()
        .map(|c| c.title)
        .collect();
    titles.sort();
    assert_eq!(
        titles,
        [
            "",
            "Anna Beispiel",
            "Ben Muster",
            "Clara Exempel",
            "Eva Fiktiv",
            "Familie",
            "Felix Platzhalter",
            "Projekt Nordlicht",
            "Sprint-Review",
        ]
    );
}

#[test]
fn seed_writes_the_readme_channels() {
    let seeded = seeded();
    let mut titles: Vec<_> = store(&seeded)
        .list_channels()
        .expect("channels")
        .into_iter()
        .map(|c| c.title)
        .collect();
    titles.sort();
    assert_eq!(titles, ["Allgemein", "Ankündigungen", "Entwicklung"]);
}

#[test]
fn seed_writes_the_readme_draft_proposals() {
    let seeded = seeded();
    let store = store(&seeded);
    let mut ids: Vec<_> = [ContextKind::Work, ContextKind::Personal]
        .into_iter()
        .flat_map(|context| store.list_drafts_by_context(context).expect("drafts"))
        .map(|d| d.id)
        .collect();
    ids.sort();
    assert_eq!(
        ids,
        [
            "seed-draft-event-q1",
            "seed-draft-reply-anna",
            "seed-draft-reply-eva",
        ]
    );
}

#[test]
fn seed_writes_outgoing_incoming_and_missed_call_history() {
    let seeded = seeded();
    let calls: Vec<_> = store(&seeded)
        .list_call_history()
        .expect("call history")
        .into_iter()
        .map(|c| (c.counterpart, c.outgoing, c.missed))
        .collect();
    assert_eq!(calls.len(), 5);
    assert!(calls.contains(&("Anna Beispiel".into(), true, false)));
    assert!(calls.contains(&("+41 79 000 00 02".into(), false, false)));
    assert!(calls.contains(&("Clara Exempel".into(), false, true)));
}

#[test]
fn seed_fills_the_news_feed_with_three_unread_items() {
    let seeded = seeded();
    let items = store(&seeded).list_news_items().expect("news");
    let unread: Vec<_> = items
        .iter()
        .filter(|i| !i.read)
        .map(|i| i.feed_id.as_str())
        .collect();
    assert_eq!(unread, ["seed-feed-1"; 3]);
}

#[test]
fn seed_stores_only_the_fake_password_for_the_sip_endpoint() {
    let seeded = seeded();
    let secret = seeded
        .secrets
        .get_secret("sip:seed-sip-work:seed-sip-endpoint")
        .expect("secret store");
    assert_eq!(secret.as_deref(), Some("seed-only-not-a-real-secret"));
}

/// Der Abgleich beim Start löscht, was der Server nicht mehr nennt: Er muss dieselben Termine haben.
#[test]
fn the_fake_server_has_the_same_events_as_the_store() {
    let seeded = seeded();
    let dav = seeded.profile.root.join("dav");
    let mut records = Vec::new();
    for dir in ["caldav/work", "caldav/home", "ics"] {
        for file in std::fs::read_dir(dav.join(dir)).expect("dav dir") {
            let ics = std::fs::read_to_string(file.expect("file").path()).expect("ics");
            records.extend(xbabel_calendar::ics::parse_ics_events(
                &ics,
                &xbabel_core::AccountId("a".into()),
                dir,
                xbabel_core::CalendarSourceKind::CalDav,
                false,
                None,
                None,
                Some("mila.muster"),
                i64::MIN / 2,
                i64::MAX / 2,
            ));
        }
    }
    let shown = |events: Vec<xbabel_core::UnifiedEvent>| {
        let mut shown: Vec<_> = events
            .into_iter()
            .map(|e| {
                (
                    (e.title, e.start_epoch_secs, e.end_epoch_secs),
                    (e.location, e.description, e.all_day_date),
                    (e.rsvp_status, e.meeting_links),
                )
            })
            .collect();
        shown.sort_by(|a, b| a.0.cmp(&b.0));
        shown
    };
    let stored = store(&seeded)
        .list_events_in_range(i64::MIN / 2, i64::MAX / 2)
        .expect("events");
    assert_eq!(
        shown(xbabel_calendar::merge_calendar_events(records)),
        shown(stored)
    );
}

#[test]
fn today_always_has_a_meeting_to_join() {
    let seeded = seeded();
    let events = store(&seeded)
        .list_events_in_range(i64::MIN / 2, i64::MAX / 2)
        .expect("events");
    let retro = events.iter().find(|e| e.title == "Retro").expect("retro");
    let start = chrono::DateTime::from_timestamp(retro.start_epoch_secs, 0).expect("time");
    let start = start.with_timezone(&chrono::Local);
    assert_eq!(start.date_naive(), chrono::Local::now().date_naive());
    assert_eq!(retro.meeting_links.len(), 1);
}
