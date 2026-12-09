//! View data for the **Person** detail: reach-out icon buttons and mail / phone rows.

use super::people::PersonPath;
use super::*;
use crate::surface::LucideIcon;

/// One reach-out icon button. `path_index` is the button's index in `person_path_buttons`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersonDetailAction {
    pub icon: LucideIcon,
    pub tooltip: String,
    pub path_index: usize,
}

/// One mail or phone of the open **Person**, drawn as a row under the header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersonDetailRow {
    pub icon: LucideIcon,
    pub value: String,
}

impl HubController {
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
        let phones = person.phones.iter().map(|value| PersonDetailRow {
            icon: LucideIcon::Phone,
            value: value.clone(),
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
                PersonDetailAction {
                    icon,
                    tooltip: format!("{verb} · {}", button.label),
                    path_index,
                }
            })
            .collect()
    }
}
