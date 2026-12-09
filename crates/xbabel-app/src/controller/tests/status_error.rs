//! Chats, Calls and the Call cockpit show one localized sentence per failure kind.
//! The raw **Provider** text stays in the log.

use super::*;
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

const RAW_SEARCH: &str = "no fresh token for https://graph.microsoft.com/User.Read";

fn teams_hub_with_directory_error(language: InterfaceLanguage) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.set_interface_language(language).expect("language");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
            .with_directory_search_error(RAW_SEARCH),
    );
    let _ = hub.search_directory_in_context("Ada");
    hub
}

#[test]
fn directory_search_failure_shows_a_german_sentence_without_the_raw_text() {
    let hub = teams_hub_with_directory_error(InterfaceLanguage::German);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some(
            "Die Personensuche von Teams antwortet gerade nicht. Chats und Anrufe funktionieren weiter."
        )
    );
}

#[test]
fn directory_search_failure_shows_an_english_sentence_without_the_raw_text() {
    let hub = teams_hub_with_directory_error(InterfaceLanguage::English);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Teams people search is not answering right now. Chats and calls still work.")
    );
}
