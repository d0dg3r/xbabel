//! View data for the **Person** detail: reach-out icon buttons and mail / phone rows.

use super::people::{PersonAddressBookSourceFields, PersonPath};
use super::*;
use crate::surface::{LucideIcon, ProviderMicroIcon, provider_micro_icon};

/// One reach-out icon button. `path_index` is the button's index in `person_path_buttons`.
/// `provider` is the micro-icon on the button, so a Teams call and a SIP call differ at sight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersonDetailAction {
    pub icon: LucideIcon,
    pub tooltip: String,
    pub path_index: usize,
    pub provider: ProviderMicroIcon,
}

/// One mail or phone of the open **Person**, drawn as a row under the header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersonDetailRow {
    pub icon: LucideIcon,
    pub value: String,
}

/// One **AddressBookSource** card under the rows: one the **Person** is on, or a switched-on
/// one that could take the **Person**. `note` carries only what the source stores differently
/// from the header and rows; it is never the name, mail, or phone again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersonDetailSource {
    pub source_id: String,
    pub name: String,
    pub holds_person: bool,
    pub note: Option<String>,
}

impl HubController {
    /// The open **Person**'s address-book cards: sources holding the **Person** first.
    pub(crate) fn person_detail_sources(&self) -> Vec<PersonDetailSource> {
        let Some(person_id) = self
            .person_sheet()
            .and_then(|sheet| sheet.person_id.clone())
        else {
            return Vec::new();
        };
        let mut cards: Vec<PersonDetailSource> = self
            .person_address_book_source_fields(&person_id)
            .into_iter()
            .map(|source| PersonDetailSource {
                note: self.person_detail_source_note(&source),
                source_id: source.source_id,
                name: source.source_name,
                holds_person: true,
            })
            .collect();
        let offered: Vec<PersonDetailSource> = self
            .switched_on_address_book_sources()
            .into_iter()
            .filter(|source| !cards.iter().any(|card| card.source_id == source.id))
            .map(|source| PersonDetailSource {
                source_id: source.id,
                name: source.name,
                holds_person: false,
                note: None,
            })
            .collect();
        cards.extend(offered);
        cards
    }

    /// Header text beside the avatar: the name alone. No «Person ·» prefix and no mail;
    /// a participant's mail is already a row because opening the sheet ensures a **Person**.
    pub(crate) fn person_detail_heading(&self) -> Option<String> {
        self.person_sheet().map(|sheet| sheet.display_name.clone())
    }

    /// Small heading above the **AddressBookSource** cards.
    pub(crate) fn person_detail_sources_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Adressbücher",
            InterfaceLanguage::English => "Address books",
        }
    }

    /// The source's own name, mails, and phones when they differ from the header and rows;
    /// `None` when the card would only repeat them.
    fn person_detail_source_note(&self, source: &PersonAddressBookSourceFields) -> Option<String> {
        let sheet = self.person_sheet()?;
        let person = self.person_mail_index.person(sheet.person_id.as_ref()?)?;
        let mut mails: Vec<String> = source
            .emails
            .iter()
            .map(|m| xbabel_core::normalize_email(m))
            .collect();
        let mut phones: Vec<String> = source
            .phones
            .iter()
            .map(|p| xbabel_core::normalize_phone(p))
            .collect();
        let (mut own_mails, mut own_phones) = (person.emails.clone(), person.phones.clone());
        for list in [&mut mails, &mut phones, &mut own_mails, &mut own_phones] {
            list.sort();
            list.dedup();
        }
        if source.display_name == sheet.display_name && mails == own_mails && phones == own_phones {
            return None;
        }
        let parts: Vec<&str> = std::iter::once(source.display_name.as_str())
            .chain(source.emails.iter().map(String::as_str))
            .chain(source.phones.iter().map(String::as_str))
            .filter(|part| !part.is_empty())
            .collect();
        Some(parts.join(" · "))
    }

    /// Mails first, then phones, of the open **Person**.
    pub(crate) fn person_detail_rows(&self) -> Vec<PersonDetailRow> {
        let Some(person) = self
            .person_sheet()
            .and_then(|sheet| sheet.person_id.as_ref())
            .and_then(|person_id| self.person_mail_index.person(person_id))
        else {
            return Vec::new();
        };
        let mails = person.emails.iter().map(|value| PersonDetailRow {
            icon: LucideIcon::Mail,
            value: value.clone(),
        });
        // The index keeps the dial-normalized phone; show the form the address book stores.
        let stored: Vec<&String> = self
            .person_mail_index
            .address_book_entries()
            .iter()
            .filter(|entry| {
                entry
                    .emails
                    .iter()
                    .any(|email| person.emails.contains(email))
            })
            .flat_map(|entry| entry.phones.iter())
            .collect();
        let phones = person.phones.iter().map(|value| PersonDetailRow {
            icon: LucideIcon::Phone,
            value: stored
                .iter()
                .find(|raw| xbabel_core::normalize_phone(raw) == *value)
                .map_or_else(|| value.clone(), |raw| (*raw).clone()),
        });
        mails.chain(phones).collect()
    }

    /// Each reach-out path of the open **Person** as an icon; the tooltip names the action and
    /// the **Account** (or the phone number) it goes through.
    pub(crate) fn person_detail_actions(&self) -> Vec<PersonDetailAction> {
        let call = match self.interface_language {
            InterfaceLanguage::German => "Anrufen",
            InterfaceLanguage::English => "Call",
        };
        self.person_path_buttons()
            .into_iter()
            .enumerate()
            .map(|(path_index, button)| {
                let (icon, verb) = match button.path {
                    PersonPath::Chat { .. } => (LucideIcon::MessageSquare, "Chat"),
                    PersonPath::Audio { .. } | PersonPath::SipAudio { .. } => {
                        (LucideIcon::Phone, call)
                    }
                    PersonPath::Video { .. } => (LucideIcon::Video, "Video"),
                };
                let provider = match &button.path {
                    PersonPath::Chat { account_id }
                    | PersonPath::Audio { account_id }
                    | PersonPath::Video { account_id } => {
                        provider_micro_icon(&self.provider_of_account(account_id))
                    }
                    PersonPath::SipAudio { .. } => provider_micro_icon(&ProviderKind::Sip),
                };
                PersonDetailAction {
                    icon,
                    tooltip: format!("{verb} · {}", button.label),
                    path_index,
                    provider,
                }
            })
            .collect()
    }
}
