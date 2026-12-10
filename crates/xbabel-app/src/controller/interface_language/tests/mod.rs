use super::*;
use xbabel_store::SqliteHubStore;

fn english_hub() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub
}

fn german_hub() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub
}

mod copy_calendar;
mod copy_chat_accounts;
mod copy_google;
mod copy_hub;
mod copy_hub_2;
mod copy_provider_errors;
mod copy_teams;
