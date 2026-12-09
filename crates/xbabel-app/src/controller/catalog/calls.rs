//! Sentences of the **Calls** section.

use super::*;

impl HubController {
    pub fn calls_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Anrufe & Meetings",
            InterfaceLanguage::English => "Calls & Meetings",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    fn hub_with_language(system_language: &str) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language(system_language);
        hub
    }

    #[test]
    fn calls_heading_follows_the_interface_language() {
        let mut hub = hub_with_language("de");
        assert_eq!(hub.calls_heading(), "Anrufe & Meetings");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(hub.calls_heading(), "Calls & Meetings");
    }
}
