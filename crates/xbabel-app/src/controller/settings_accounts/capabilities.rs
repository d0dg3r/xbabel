//! What an **Account** can do, as plain-word chips in the active **InterfaceLanguage**.
//! One map serves the **Account** card and the **Provider** catalog tile.
use super::*;

/// One capability chip of an **Account** or a catalog **Provider**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AccountCapability {
    Chat,
    Channel,
    Call,
    Presence,
    Calendar,
    Mail,
    AddressBook,
    Meeting,
}

impl AccountCapability {
    /// Plain word for this chip; never a compound glossary identifier.
    pub(crate) fn label(self, language: InterfaceLanguage) -> &'static str {
        match (self, language) {
            (Self::Chat, _) => "Chat",
            (Self::Channel, InterfaceLanguage::German) => "Kanal",
            (Self::Channel, InterfaceLanguage::English) => "Channel",
            (Self::Call, InterfaceLanguage::German) => "Anruf",
            (Self::Call, InterfaceLanguage::English) => "Call",
            (Self::Presence, InterfaceLanguage::German) => "Präsenz",
            (Self::Presence, InterfaceLanguage::English) => "Presence",
            (Self::Calendar, InterfaceLanguage::German) => "Kalender",
            (Self::Calendar, InterfaceLanguage::English) => "Calendar",
            (Self::Mail, _) => "Mail",
            (Self::AddressBook, InterfaceLanguage::German) => "Adressbuch",
            (Self::AddressBook, InterfaceLanguage::English) => "Address book",
            (Self::Meeting, _) => "Meeting",
        }
    }
}

/// The chips of `capabilities` in `language`, in order.
pub(crate) fn capability_labels(
    capabilities: &[AccountCapability],
    language: InterfaceLanguage,
) -> Vec<String> {
    capabilities
        .iter()
        .map(|capability| capability.label(language).to_string())
        .collect()
}

impl StudioProvider {
    pub(super) fn capabilities(self) -> &'static [AccountCapability] {
        use AccountCapability::*;
        match self {
            Self::TeamsOrg => &[Chat, Channel, Call, Presence, Calendar, Mail, Meeting],
            Self::TeamsPersonal => &[Chat, Meeting, Calendar],
            Self::Google => &[Calendar, Meeting, AddressBook, Mail],
            Self::AppleIcloud | Self::Nextcloud | Self::CustomCaldav | Self::Ics => &[Calendar],
            Self::Slack => &[Chat, Channel],
            Self::Matrix | Self::Plugin => &[Chat],
            Self::Talk => &[Chat, Meeting],
            Self::Sip => &[Call],
            Self::Imap => &[Mail],
            Self::CardDav => &[AddressBook],
        }
    }
}
