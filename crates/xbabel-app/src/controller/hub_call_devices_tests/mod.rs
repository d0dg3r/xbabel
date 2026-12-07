use super::*;
use xbabel_core::DeviceChoice;
use xbabel_store::SqliteHubStore;

fn boot_backup_hub(dir: &std::path::Path) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot_with_secrets(
        HubConfig::default(),
        Some(dir.join("config.toml")),
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot")
}

fn microphone_labels(card: &HubCallDevicesCard) -> Vec<&str> {
    card.rows
        .iter()
        .find(|row| row.label == "Mikrofon")
        .expect("microphone row")
        .options
        .iter()
        .map(|option| option.label.as_str())
        .collect()
}

mod devices;
mod devices_2;
mod devices_3;
mod devices_4;
mod saved;
mod saved_2;
mod saved_3;
