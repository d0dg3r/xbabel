//! The Teams-Sessions row on **Settings** speaks the **InterfaceLanguage** of the **Hub**:
//! the same stop verb as the **Account** card, and a sentence instead of raw browser text.
use super::*;
use xbabel_core::AccountId;

fn hub_in(language: &str) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language(language);
    hub
}

#[test]
fn german_teams_sessions_stop_uses_the_account_card_verb_stoppen() {
    let hub = hub_in("de");
    assert_eq!(hub.settings_stop_action(), "Stoppen");
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::Stop),
        "Stoppen"
    );
}

#[test]
fn english_teams_sessions_stop_uses_the_account_card_verb_stop() {
    let hub = hub_in("en");
    assert_eq!(hub.settings_stop_action(), "Stop");
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::Stop),
        "Stop"
    );
}

const RAW_PAGE_SCRIPT: &str = "browser protocol error: page script failed: SecurityError: Failed to read the 'localStorage' property from 'Window'";

fn teams_hub_whose_session_failed(language: &str) -> (HubController, AccountId) {
    let mut hub = hub_in(language);
    let account_id = AccountId("teams:org:1".into());
    hub.teams_start_errors
        .insert(account_id.clone(), RAW_PAGE_SCRIPT.into());
    (hub, account_id)
}

#[test]
fn german_teams_sessions_status_is_a_sentence_instead_of_the_raw_browser_text() {
    let (hub, account_id) = teams_hub_whose_session_failed("de");
    assert_eq!(
        hub.settings_teams_session_status(&account_id).as_deref(),
        Some(
            "Die Sitzung von Teams meldet einen Fehler. Öffne das Fenster oder melde dich neu an."
        )
    );
}

#[test]
fn english_teams_sessions_status_is_a_sentence_instead_of_the_raw_browser_text() {
    let (hub, account_id) = teams_hub_whose_session_failed("en");
    assert_eq!(
        hub.settings_teams_session_status(&account_id).as_deref(),
        Some("The Teams session reported an error. Open the window or sign in again.")
    );
}
