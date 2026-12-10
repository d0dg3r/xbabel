//! **Account** capability chips: plain words in the active **InterfaceLanguage**.
use super::*;
use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

fn google_hub(language: &str) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        calendar_sources: vec![CalendarSourceConfig {
            id: "src-google-1".into(),
            account_id: AccountId("google:1".into()),
            kind: CalendarSourceKind::GoogleCalendar,
            context: ContextKind::Personal,
            name: "Google Privat".into(),
            color_hex: "#34A853".into(),
            enabled: true,
            writable: true,
            url: "https://www.googleapis.com/calendar/v3".into(),
            username: Some("joe@example.com".into()),
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language(language);
    hub
}

fn google_chips(hub: &HubController) -> Vec<String> {
    hub.settings_account_groups()
        .into_iter()
        .flat_map(|group| group.accounts)
        .find(|row| row.account_id == AccountId("google:1".into()))
        .expect("google row")
        .capability_tags
}

#[test]
fn english_google_account_capabilities_are_plain_word_chips() {
    let hub = google_hub("en");
    assert_eq!(
        google_chips(&hub),
        vec!["Calendar", "Meeting", "Address book", "Mail"]
    );
}
