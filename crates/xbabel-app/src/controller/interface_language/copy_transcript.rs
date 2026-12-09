//! Visible copy of a **Transcript**: the cockpit control, the speech run and the
//! **Transcript**s at the **Conversation** of the **Call**.

use super::*;

impl HubController {
    /// The cockpit control before capture starts.
    pub(crate) fn call_transcript_start_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Transkript",
            InterfaceLanguage::English => "Transcript",
        }
    }

    /// The cockpit control while the microphone is captured.
    pub(crate) fn call_transcript_running_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Transkript läuft",
            InterfaceLanguage::English => "Transcript running",
        }
    }

    /// Progress of the speech run after the **Call**.
    pub(crate) fn call_transcript_progress_label(&self, percent: u8) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Transkript wird geschrieben … {percent} %"),
            InterfaceLanguage::English => format!("Writing transcript … {percent} %"),
        }
    }

    /// The speaker of a line from the user's microphone.
    pub(crate) fn transcript_own_side_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Ich",
            InterfaceLanguage::English => "Me",
        }
    }

    /// The speaker of a line from the other side of the **Call**.
    pub(crate) fn transcript_remote_side_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Gegenseite",
            InterfaceLanguage::English => "Other side",
        }
    }

    /// Heading of one **Transcript** at the **Conversation**.
    pub(crate) fn transcript_heading(&self, when: Option<&str>) -> String {
        let name = match self.interface_language {
            InterfaceLanguage::German => "Transkript",
            InterfaceLanguage::English => "Transcript",
        };
        match when {
            Some(when) => format!("{name} · {when}"),
            None => name.to_string(),
        }
    }

    /// Copies a **Transcript** as plain text.
    pub fn transcript_copy_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kopieren",
            InterfaceLanguage::English => "Copy",
        }
    }

    /// Deletes a **Transcript**.
    pub fn transcript_delete_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Löschen",
            InterfaceLanguage::English => "Delete",
        }
    }

    /// The consent request sent into the **Conversation** of the **Call**: German and English,
    /// whatever the **InterfaceLanguage**, because the other **Participant** reads it.
    pub(crate) fn transcript_consent_request(&self, account_name: &str) -> String {
        format!(
            "{account_name} möchte diesen Call lokal auf diesem Computer transkribieren \
             (keine Cloud). Bitte antworte mit «ja» / «yes», um zuzustimmen, oder \
             «nein» / «no», um abzulehnen.\n{account_name} would like to transcribe this call \
             locally on this computer (no cloud). Please reply «ja» / «yes» to agree, or \
             «nein» / «no» to decline."
        )
    }
}
