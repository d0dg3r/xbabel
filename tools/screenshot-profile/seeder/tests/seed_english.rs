//! Englischer Seed (`en`) in ein temporäres Profil und über die echte Store-API zurücklesen.
//! Die erwarteten Namen stehen in `tools/screenshot-profile/README.md` («What is seeded»).

use tempfile::TempDir;
use xbabel_core::InMemorySecretStore;
use xbabel_core::domain::ContextKind;
use xbabel_screenshot_seeder::{SeedLanguage, SeedProfile, seed_in};
use xbabel_store::{DraftStore, HubStore, NewsStore, SqliteHubStore, load_config};

struct Seeded {
    _dir: TempDir,
    profile: SeedProfile,
}

fn seeded(language: SeedLanguage) -> Seeded {
    let dir = tempfile::tempdir().expect("temp profile");
    let assets = dir.path().join("assets");
    let avatars = assets.join("avatars");
    std::fs::create_dir_all(&avatars).expect("avatar dir");
    for slug in ["anna", "ben", "clara", "eva", "felix", "greta"] {
        std::fs::write(avatars.join(format!("{slug}.png")), b"png").expect("avatar");
    }
    let profile = SeedProfile::under(&dir.path().join("profile"));
    let mut secrets = InMemorySecretStore::default();
    seed_in(&profile, &mut secrets, &assets, language).expect("seed");
    Seeded { _dir: dir, profile }
}

fn store(seeded: &Seeded) -> SqliteHubStore {
    SqliteHubStore::open(&seeded.profile.sqlite_db).expect("open seeded store")
}

#[test]
fn english_seed_writes_english_account_names() {
    let seeded = seeded(SeedLanguage::En);
    let config = load_config(&seeded.profile.config_file).expect("config");
    let names: Vec<_> = config
        .accounts
        .iter()
        .map(|a| a.display_name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "Example Corp",
            "Matrix personal",
            "Work contacts",
            "Personal contacts",
            "Work calendar",
            "Personal calendar",
            "Waste collection",
            "Office phone",
        ]
    );
}

/// Die `FN`-Namen der vCards, die der Fake-CardDAV ausliefert.
fn vcard_names(seeded: &Seeded) -> Vec<String> {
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
    names
}

#[test]
fn english_seed_serves_english_persons_from_the_fake_carddav() {
    let seeded = seeded(SeedLanguage::En);
    assert_eq!(
        vcard_names(&seeded),
        [
            "Anna Example",
            "Ben Sample",
            "Clara Specimen",
            "David Draft",
            "Eva Fiction",
            "Felix Placeholder",
            "Greta Sample",
        ]
    );
}

#[test]
fn english_seed_writes_english_calendar_sources() {
    let seeded = seeded(SeedLanguage::En);
    let config = load_config(&seeded.profile.config_file).expect("config");
    let sources: Vec<_> = config
        .calendar_sources
        .iter()
        .map(|s| (s.name.as_str(), s.color_hex.as_str(), s.writable))
        .collect();
    assert_eq!(
        sources,
        [
            ("Work", "#4F8BE8", true),
            ("Personal", "#3FB37F", true),
            ("Waste collection", "#D4A84B", false),
        ]
    );
}

#[test]
fn english_seed_writes_english_quick_links() {
    let seeded = seeded(SeedLanguage::En);
    let config = load_config(&seeded.profile.config_file).expect("config");
    let links: Vec<_> = config
        .quick_links
        .iter()
        .map(|l| (l.label.as_str(), l.url.as_str()))
        .collect();
    assert_eq!(
        links,
        [
            ("Intranet", "https://intranet.example.com"),
            ("Club website", "https://club.example.org"),
        ]
    );
}

#[test]
fn english_seed_writes_english_unified_events() {
    let seeded = seeded(SeedLanguage::En);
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
            "1:1 with Anna",
            "Brunch at Eva's",
            "Choir rehearsal",
            "Client meeting Sample Ltd",
            "Dentist",
            "Lunch with Ben",
            "Paper collection",
            "Q1 planning",
            "Retro",
            "Sprint review",
            "Team stand-up",
        ]
    );
}

#[test]
fn english_seed_writes_english_conversations() {
    let seeded = seeded(SeedLanguage::En);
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
            "Anna Example",
            "Ben Sample",
            "Clara Specimen",
            "Eva Fiction",
            "Family",
            "Felix Placeholder",
            "Project Northern Lights",
            "Sprint review",
        ]
    );
}

#[test]
fn english_seed_writes_english_channels() {
    let seeded = seeded(SeedLanguage::En);
    let mut titles: Vec<_> = store(&seeded)
        .list_channels()
        .expect("channels")
        .into_iter()
        .map(|c| c.title)
        .collect();
    titles.sort();
    assert_eq!(titles, ["Announcements", "Development", "General"]);
}

#[test]
fn english_seed_fills_the_news_feed_with_english_items() {
    let seeded = seeded(SeedLanguage::En);
    let mut titles: Vec<_> = store(&seeded)
        .list_news_items()
        .expect("news")
        .into_iter()
        .map(|i| i.title)
        .collect();
    titles.sort();
    assert_eq!(
        titles,
        [
            "Christmas dinner: sign-up open",
            "New coffee machine on the 3rd floor",
            "Release 2.4 has rolled out",
        ]
    );
}

#[test]
fn english_seed_writes_the_english_rss_feed_for_the_fake_dav() {
    let seeded = seeded(SeedLanguage::En);
    let rss = std::fs::read_to_string(seeded.profile.root.join("dav/news/rss.xml")).expect("rss");
    let titles: Vec<_> = rss
        .split("<title>")
        .skip(1)
        .filter_map(|part| part.split_once("</title>"))
        .map(|(title, _)| title)
        .collect();
    assert_eq!(
        titles,
        [
            "Example News",
            "New coffee machine on the 3rd floor",
            "Release 2.4 has rolled out",
            "Christmas dinner: sign-up open",
        ]
    );
}

#[test]
fn english_seed_writes_english_draft_proposals() {
    let seeded = seeded(SeedLanguage::En);
    let store = store(&seeded);
    let mut drafts: Vec<_> = [ContextKind::Work, ContextKind::Personal]
        .into_iter()
        .flat_map(|context| store.list_drafts_by_context(context).expect("drafts"))
        .map(|d| (d.id, d.title, d.body))
        .collect();
    drafts.sort();
    assert_eq!(
        drafts,
        [
            (
                "seed-draft-event-q1".to_string(),
                Some("Kick-off Northern Lights phase 2".to_string()),
                "Suggested from the chat “Project Northern Lights”.".to_string(),
            ),
            (
                "seed-draft-reply-anna".to_string(),
                None,
                "Thanks Anna, I'll go through the slides by tomorrow morning.".to_string(),
            ),
            (
                "seed-draft-reply-eva".to_string(),
                None,
                "I'd love to, I'll bring fresh bread!".to_string(),
            ),
        ]
    );
}

/// Wortteile der deutschen Fixture-Namen (README «What is seeded»), die im englischen Seed
/// nirgends vorkommen dürfen.
const GERMAN_FIXTURE_NAMES: &[&str] = &[
    "Beispiel",
    "Muster",
    "Exempel",
    "Probst",
    "Fiktiv",
    "Platzhalter",
    "Hanna Demo",
    "Nordlicht",
    "Abfall",
    "Papiersammlung",
    "Bürotelefon",
    "Empfang",
    "Kontakte",
    "Kalender",
    "Arbeit",
    "privat",
    "Privat",
    "Familie",
    "Allgemein",
    "Entwicklung",
    "Ankündigungen",
    "Vereinsseite",
    "Raum",
];

/// Alles, was der englische Seed über Konfiguration und Store-API zurückgibt, als Text.
fn everything_read_back(seeded: &Seeded) -> String {
    let config = load_config(&seeded.profile.config_file).expect("config");
    let store = store(seeded);
    let drafts: Vec<_> = [ContextKind::Work, ContextKind::Personal]
        .into_iter()
        .flat_map(|context| store.list_drafts_by_context(context).expect("drafts"))
        .collect();
    format!(
        "{config:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{drafts:?}\n{:?}",
        store.list_local_people().expect("local people"),
        store
            .list_events_in_range(i64::MIN / 2, i64::MAX / 2)
            .expect("events"),
        store.list_conversations().expect("conversations"),
        store.list_channels().expect("channels"),
        store.list_call_history().expect("call history"),
        store.list_news_items().expect("news"),
        vcard_names(seeded),
        std::fs::read_to_string(seeded.profile.root.join("dav/news/rss.xml")).expect("rss"),
    )
}

#[test]
fn english_seed_reads_back_without_any_german_fixture_name() {
    let seeded = seeded(SeedLanguage::En);
    let text = everything_read_back(&seeded);
    let found: Vec<_> = GERMAN_FIXTURE_NAMES
        .iter()
        .filter(|name| text.contains(*name))
        .collect();
    assert!(
        found.is_empty(),
        "German fixture names in the English seed: {found:?}"
    );
}

/// Anzahl je Art, so wie die **Hub** sie über Konfiguration und Store-API liest.
fn counts_per_kind(seeded: &Seeded) -> Vec<(&'static str, usize)> {
    let config = load_config(&seeded.profile.config_file).expect("config");
    let store = store(seeded);
    let drafts = [ContextKind::Work, ContextKind::Personal]
        .into_iter()
        .map(|context| store.list_drafts_by_context(context).expect("drafts").len())
        .sum();
    vec![
        ("accounts", config.accounts.len()),
        ("address books", config.address_book_sources.len()),
        ("calendar sources", config.calendar_sources.len()),
        ("speed dials", config.speed_dials.len()),
        ("quick links", config.quick_links.len()),
        ("news feeds", config.news_feeds.len()),
        ("persons", vcard_names(seeded).len()),
        (
            "local persons",
            store.list_local_people().expect("people").len(),
        ),
        (
            "events",
            store
                .list_events_in_range(i64::MIN / 2, i64::MAX / 2)
                .expect("events")
                .len(),
        ),
        (
            "conversations",
            store.list_conversations().expect("conversations").len(),
        ),
        ("channels", store.list_channels().expect("channels").len()),
        ("calls", store.list_call_history().expect("calls").len()),
        ("news items", store.list_news_items().expect("news").len()),
        ("drafts", drafts),
    ]
}

#[test]
fn english_seed_has_the_german_counts_per_kind() {
    let expected = vec![
        ("accounts", 8),
        ("address books", 2),
        ("calendar sources", 3),
        ("speed dials", 2),
        ("quick links", 2),
        ("news feeds", 1),
        ("persons", 7),
        ("local persons", 1),
        ("events", 11),
        ("conversations", 9),
        ("channels", 3),
        ("calls", 5),
        ("news items", 3),
        ("drafts", 3),
    ];
    assert_eq!(counts_per_kind(&seeded(SeedLanguage::De)), expected);
    assert_eq!(counts_per_kind(&seeded(SeedLanguage::En)), expected);
}
