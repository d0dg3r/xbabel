//! View data for the **Personen** list header, group label, and calm empty states.

use super::*;

/// The **Personen** list header: localized title and how many **Person** rows are listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonenListHeader {
    pub title: &'static str,
    pub count: usize,
}

impl HubController {
    /// Title and **Person** count for the **Personen** list header. **DirectoryPerson** hits do not count.
    pub fn personen_list_header(&self) -> PersonenListHeader {
        let count = self
            .personen_search_rows()
            .iter()
            .filter(|row| matches!(row, PersonenListEntry::Person(_)))
            .count();
        PersonenListHeader {
            title: match self.interface_language {
                InterfaceLanguage::German => "Personen",
                InterfaceLanguage::English => "People",
            },
            count,
        }
    }

    /// Calm sentence for an empty **Personen** list; `None` while any row is listed.
    pub fn personen_list_placeholder(&self) -> Option<&'static str> {
        if !self.personen_search_rows().is_empty() {
            return None;
        }
        let searching = !self.personen_search_text().trim().is_empty();
        Some(match (self.interface_language, searching) {
            (InterfaceLanguage::German, true) => "Keine Person passt zu dieser Suche.",
            (InterfaceLanguage::English, true) => "No Person matches this search.",
            (InterfaceLanguage::German, false) => {
                "Noch keine Personen. Lege eine an oder schalte ein Adressbuch ein."
            }
            (InterfaceLanguage::English, false) => {
                "No People yet. Add one or switch on an address book."
            }
        })
    }

    /// Calm sentence for the sheet while no **Person** is selected.
    pub fn person_sheet_placeholder(&self) -> Option<&'static str> {
        if self.person_sheet().is_some() {
            return None;
        }
        Some(match self.interface_language {
            InterfaceLanguage::German => "Wähle eine Person, um ihre Kontaktwege zu sehen.",
            InterfaceLanguage::English => "Choose a Person to see how to reach them.",
        })
    }

    /// Group label above **DirectoryPerson** hits in the **Personen** list.
    pub fn personen_directory_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verzeichnis",
            InterfaceLanguage::English => "Directory",
        }
    }

    /// Secondary line of a **DirectoryPerson** hit: its mail, never the **Account** label.
    /// A **DirectoryPerson** carries no phone, so without a mail the row shows the name only.
    pub(crate) fn personen_directory_secondary(
        &self,
        directory_person: &xbabel_core::DirectoryPerson,
    ) -> Option<String> {
        directory_person.email.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::{AddressBookEntry, DirectoryPerson};
    use xbabel_store::SqliteHubStore;

    fn hub_with_people(names: &[&str]) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.person_mail_index_mut().ingest_address_book(
            names
                .iter()
                .map(|name| AddressBookEntry {
                    source_id: "book".into(),
                    display_name: (*name).into(),
                    emails: vec![format!("{}@example.org", name.to_lowercase())],
                    phones: Vec::new(),
                    image: None,
                    context: ContextKind::Work,
                })
                .collect(),
        );
        hub
    }

    #[test]
    fn personen_header_counts_listed_people_in_the_interface_language() {
        let mut hub = hub_with_people(&["Ada", "Grace"]);
        assert_eq!(
            hub.personen_list_header(),
            PersonenListHeader {
                title: "Personen",
                count: 2
            }
        );
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(hub.personen_list_header().title, "People");
    }

    #[test]
    fn personen_header_count_ignores_directory_hits() {
        let mut hub = hub_with_people(&["Ada"]);
        hub.config.accounts.push(AccountConfig {
            id: AccountId("work".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        });
        hub.set_personen_search_text("ad");
        hub.search.store_personen(
            vec![DirectoryPerson {
                id: "8:orgid:adam".into(),
                display_name: "Adam".into(),
                email: Some("adam@example.org".into()),
                account_id: AccountId("work".into()),
            }],
            None,
        );
        assert!(
            hub.personen_search_rows()
                .iter()
                .any(|row| matches!(row, PersonenListEntry::Directory { .. })),
            "fixture must list the directory hit"
        );
        assert_eq!(hub.personen_list_header().count, 1);
    }

    #[test]
    fn personen_placeholder_names_an_empty_list_and_a_search_without_hits() {
        let mut empty = hub_with_people(&[]);
        assert_eq!(
            empty.personen_list_placeholder(),
            Some("Noch keine Personen. Lege eine an oder schalte ein Adressbuch ein.")
        );
        empty
            .set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(
            empty.personen_list_placeholder(),
            Some("No People yet. Add one or switch on an address book.")
        );

        let mut searched = hub_with_people(&["Ada"]);
        assert_eq!(searched.personen_list_placeholder(), None);
        searched.set_personen_search_text("zzz");
        assert_eq!(
            searched.personen_list_placeholder(),
            Some("Keine Person passt zu dieser Suche.")
        );
        searched
            .set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(
            searched.personen_list_placeholder(),
            Some("No Person matches this search.")
        );
    }

    #[test]
    fn person_sheet_placeholder_shows_until_a_person_is_chosen() {
        let mut hub = hub_with_people(&["Ada"]);
        assert_eq!(
            hub.person_sheet_placeholder(),
            Some("Wähle eine Person, um ihre Kontaktwege zu sehen.")
        );
        let person_id = hub.personen_list()[0].person_id.clone();
        hub.choose_personen_row(&person_id, 0);
        assert_eq!(hub.person_sheet_placeholder(), None);

        let mut english = hub_with_people(&["Ada"]);
        english
            .set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(
            english.person_sheet_placeholder(),
            Some("Choose a Person to see how to reach them.")
        );
    }

    #[test]
    fn personen_directory_heading_follows_the_interface_language() {
        let mut hub = hub_with_people(&[]);
        assert_eq!(hub.personen_directory_heading(), "Verzeichnis");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(hub.personen_directory_heading(), "Directory");
    }
    #[test]
    fn personen_directory_hit_secondary_line_is_its_mail_not_the_account_label() {
        let mut hub = hub_with_people(&[]);
        hub.config.accounts.push(AccountConfig {
            id: AccountId("work".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        });
        let adam = DirectoryPerson {
            id: "8:orgid:adam".into(),
            display_name: "Adam".into(),
            email: Some("adam@example.org".into()),
            account_id: AccountId("work".into()),
        };
        assert_eq!(
            hub.personen_directory_secondary(&adam),
            Some("adam@example.org".to_string())
        );
    }
}
