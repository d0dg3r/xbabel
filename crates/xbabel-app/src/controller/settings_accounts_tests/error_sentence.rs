//! The **Account** card on **Settings** shows one localized sentence per failure kind.
//! The raw browser or **Provider** text stays in the log.
use super::*;
use xbabel_core::{AccountId, ContextKind, ProviderKind};
use xbabel_store::AccountConfig;

const RAW_PAGE_SCRIPT: &str = "browser protocol error: page script failed: SecurityError: Failed to read the 'localStorage' property from 'Window'\n    at <anonymous>:127:4";

fn teams_hub_whose_account_failed(language: &str, raw: &str) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:1".into()),
            display_name: "Beispiel AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language(language);
    hub.teams_start_errors
        .insert(AccountId("teams:org:1".into()), raw.into());
    hub.select_settings_account(AccountId("teams:org:1".into()));
    hub
}

#[test]
fn german_account_card_shows_a_sentence_instead_of_the_raw_browser_text() {
    let hub = teams_hub_whose_account_failed("de", RAW_PAGE_SCRIPT);
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(
        detail.error_banner.as_deref(),
        Some(
            "Die Sitzung von Teams meldet einen Fehler. Öffne das Fenster oder melde dich neu an."
        )
    );
}

#[test]
fn english_account_card_shows_a_sentence_instead_of_the_raw_browser_text() {
    let hub = teams_hub_whose_account_failed("en", RAW_PAGE_SCRIPT);
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(
        detail.error_banner.as_deref(),
        Some("The Teams session reported an error. Open the window or sign in again.")
    );
}

#[test]
fn raw_account_card_error_is_logged_once_per_change_not_every_tick() {
    let mut hub = teams_hub_whose_account_failed("de", RAW_PAGE_SCRIPT);
    let _ = crate::controller::chats::take_written_error_log_lines();

    hub.refresh_stream(12);
    hub.refresh_stream(12);
    hub.teams_start_errors
        .insert(AccountId("teams:org:1".into()), "cdp socket closed".into());
    hub.refresh_stream(12);
    hub.refresh_stream(12);

    let account_lines: Vec<String> = crate::controller::chats::take_written_error_log_lines()
        .into_iter()
        .filter(|line| line.starts_with("xbabel-account-error "))
        .collect();
    assert_eq!(
        account_lines,
        vec![
            format!("xbabel-account-error teams:org:1 {RAW_PAGE_SCRIPT}"),
            "xbabel-account-error teams:org:1 cdp socket closed".to_string(),
        ]
    );
}

#[test]
fn german_account_card_keeps_a_catalog_sentence_whose_german_text_is_the_raw_text() {
    let hub = teams_hub_whose_account_failed("de", "Teams-Seite nicht bereit");
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(
        detail.error_banner.as_deref(),
        Some("Teams-Seite nicht bereit")
    );
}
