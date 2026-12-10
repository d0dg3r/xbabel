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
