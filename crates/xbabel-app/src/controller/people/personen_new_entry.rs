//! View data behind `UserPlus` in **Personen**: the new-**Person** form, or the address-book hint.

use super::*;

/// What `UserPlus` opens in **Personen**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PersonenNewEntry {
    /// No switched-on **AddressBookSource**: Save would have nowhere to write.
    Hint(PersonenAddressBookHint),
    /// The form card: labelled fields and the **AddressBookSource** the new **Person** goes to.
    Form(PersonenNewForm),
}

/// Labels and source choice of the new-**Person** form card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersonenNewForm {
    pub name_label: &'static str,
    pub email_label: &'static str,
    pub phone_label: &'static str,
    pub source_label: &'static str,
    pub sources: Vec<SwitchedOnAddressBookSource>,
}

/// The no-address-book hint and the **Settings** area its control opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersonenAddressBookHint {
    pub sentence: &'static str,
    pub action: &'static str,
    pub settings_area: SettingsArea,
}

impl HubController {
    /// The new-**Person** entry: the hint while no **AddressBookSource** is switched on, else the form.
    pub(crate) fn personen_new_entry(&self) -> PersonenNewEntry {
        let sources = self.switched_on_address_book_sources();
        if !sources.is_empty() {
            return PersonenNewEntry::Form(PersonenNewForm {
                name_label: self.personen_name_placeholder(),
                email_label: self.personen_email_placeholder(),
                phone_label: self.personen_phone_placeholder(),
                source_label: match self.interface_language {
                    InterfaceLanguage::German => "Adressbuch",
                    InterfaceLanguage::English => "Address book",
                },
                sources,
            });
        }
        let (sentence, action) = match self.interface_language {
            InterfaceLanguage::German => (
                "Schalte unter Einstellungen → Konten ein Adressbuch ein",
                "Einstellungen öffnen",
            ),
            InterfaceLanguage::English => (
                "Switch on an address book under Settings → Accounts",
                "Open Settings",
            ),
        };
        PersonenNewEntry::Hint(PersonenAddressBookHint {
            sentence,
            action,
            settings_area: SettingsArea::Accounts,
        })
    }

    /// The hint's control: **Settings** at the **Account**s area, where an address book is switched on.
    pub(crate) fn open_personen_address_book_settings(&mut self) {
        self.personen_new_entry_open = false;
        self.set_section(HubSection::Settings);
        self.select_settings_area(SettingsArea::Accounts);
    }

    /// Whether `UserPlus` shows its form or hint above the **Personen** rows.
    pub(crate) fn personen_new_entry_open(&self) -> bool {
        self.personen_new_entry_open
    }

    /// `UserPlus`: opens the form or hint, or closes it and drops the half-typed **Person**.
    pub(crate) fn toggle_personen_new_entry(&mut self) -> bool {
        self.personen_new_entry_open = !self.personen_new_entry_open;
        if !self.personen_new_entry_open {
            self.cancel_new_person();
        }
        self.personen_new_entry_open
    }

    /// Hides the form or hint after Save, Cancel, or an edit of a source row.
    pub(crate) fn close_personen_new_entry(&mut self) {
        self.personen_new_entry_open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::{AddressBookSourceConfig, AddressBookSourceKind};
    use xbabel_store::SqliteHubStore;

    fn hub_with_sources(sources: Vec<AddressBookSourceConfig>) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            address_book_sources: sources,
            ..HubConfig::default()
        };
        HubController::boot(config, Box::new(store)).expect("boot")
    }

    #[test]
    fn new_person_entry_without_an_address_book_hints_at_settings_accounts() {
        let mut hub = hub_with_sources(Vec::new());
        assert_eq!(
            hub.personen_new_entry(),
            PersonenNewEntry::Hint(PersonenAddressBookHint {
                sentence: "Schalte unter Einstellungen → Konten ein Adressbuch ein",
                action: "Einstellungen öffnen",
                settings_area: SettingsArea::Accounts,
            })
        );
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        let PersonenNewEntry::Hint(hint) = hub.personen_new_entry() else {
            panic!("expected the hint");
        };
        assert_eq!(
            (hint.sentence, hint.action),
            (
                "Switch on an address book under Settings → Accounts",
                "Open Settings"
            )
        );
    }
    fn book(id: &str, name: &str, enabled: bool) -> AddressBookSourceConfig {
        AddressBookSourceConfig {
            id: id.into(),
            account_id: AccountId("work".into()),
            kind: AddressBookSourceKind::CardDav,
            context: ContextKind::Work,
            name: name.into(),
            enabled,
            url: String::new(),
            username: None,
        }
    }

    #[test]
    fn new_person_entry_with_a_switched_on_address_book_offers_the_form_and_its_source_choice() {
        let hub = hub_with_sources(vec![
            book("home", "Privat", true),
            book("old", "Alt", false),
        ]);
        let PersonenNewEntry::Form(form) = hub.personen_new_entry() else {
            panic!("expected the form");
        };
        assert_eq!(form.source_label, "Adressbuch");
        assert_eq!(
            form.sources,
            vec![SwitchedOnAddressBookSource {
                id: "home".into(),
                name: "Privat".into(),
            }]
        );
    }
    #[test]
    fn address_book_hint_control_opens_settings_at_the_accounts_area() {
        let mut hub = hub_with_sources(Vec::new());
        hub.open_personen();
        hub.select_settings_area(SettingsArea::Sync);
        hub.open_personen_address_book_settings();
        assert_eq!(
            (hub.section(), hub.selected_settings_area()),
            (HubSection::Settings, SettingsArea::Accounts)
        );
    }
}
