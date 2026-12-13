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

    /// The cockpit control once the tap stopped at its four-hour cap.
    pub(crate) fn call_transcript_cap_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Transkript: 4-Stunden-Grenze erreicht",
            InterfaceLanguage::English => "Transcript: 4-hour limit reached",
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

    /// After the heading of a **Transcript** the store refused: it lives only in this **Hub**.
    pub(crate) fn transcript_unsaved_mark(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "nicht gespeichert",
            InterfaceLanguage::English => "not saved",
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

    /// The consent request sent into the **Conversation** of the **Call**, in «Sprache der
    /// Anfrage» whatever the **InterfaceLanguage**, because the other **Participant** reads it.
    pub(crate) fn transcript_consent_request(
        &self,
        account_name: &str,
        language: crate::controller::TranscriptRequestLanguage,
    ) -> String {
        use crate::controller::TranscriptRequestLanguage;
        let german = format!(
            "{account_name} möchte diesen Call lokal auf diesem Computer transkribieren \
             (keine Cloud). Bitte antworte mit «ja» / «yes», um zuzustimmen, oder \
             «nein» / «no», um abzulehnen."
        );
        let english = format!(
            "{account_name} would like to transcribe this call locally on this computer \
             (no cloud). Please reply «ja» / «yes» to agree, or «nein» / «no» to decline."
        );
        match language {
            TranscriptRequestLanguage::Both => format!("{german}\n{english}"),
            TranscriptRequestLanguage::German => german,
            TranscriptRequestLanguage::English => english,
        }
    }

    /// The desktop notice when a **Transcript** is stored.
    pub(crate) fn transcript_ready_summary(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Transkript bereit",
            InterfaceLanguage::English => "Transcript ready",
        }
    }

    /// Starts the speech run of a **Call** that waits («Nur auf Klick»).
    pub(crate) fn transcript_write_now_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Jetzt schreiben",
            InterfaceLanguage::English => "Write now",
        }
    }

    /// Beside «Jetzt schreiben»: the waiting audio stays in memory only.
    pub(crate) fn transcript_write_now_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Der Ton geht verloren, wenn xbabel beendet wird.",
            InterfaceLanguage::English => "The audio is lost when xbabel quits.",
        }
    }

    /// The cockpit choice that also transcribes the other side, after consent.
    pub(crate) fn call_transcript_whole_call_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Ganzer Call",
            InterfaceLanguage::English => "Whole call",
        }
    }

    /// Sends the consent request from the cockpit.
    pub(crate) fn transcript_consent_send_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Anfrage senden",
            InterfaceLanguage::English => "Send request",
        }
    }

    /// The remote side is paused for newcomers who have not agreed yet.
    pub(crate) fn transcript_consent_paused(&self, names: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Pausiert, bis zugestimmt hat: {names}"),
            InterfaceLanguage::English => format!("Paused until they agree: {names}"),
        }
    }

    /// Sends the request again after a newcomer joined.
    pub(crate) fn transcript_consent_ask_again_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Erneut anfragen",
            InterfaceLanguage::English => "Ask again",
        }
    }

    /// Marks a **Participant** who agreed aloud.
    pub(crate) fn transcript_consent_spoken_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "mündlich",
            InterfaceLanguage::English => "verbally",
        }
    }

    /// One cockpit chip: the **Participant** and their **TranscriptConsent**.
    pub(crate) fn transcript_consent_chip_label(
        &self,
        consent: &xbabel_core::TranscriptConsent,
    ) -> String {
        use xbabel_core::{TranscriptConsentAnswer, TranscriptConsentWay};
        let german = self.interface_language == InterfaceLanguage::German;
        let answer = match (consent.answer, german) {
            (TranscriptConsentAnswer::Waiting, true) => "wartet",
            (TranscriptConsentAnswer::Waiting, false) => "waiting",
            (TranscriptConsentAnswer::Agreed, true) => "zugestimmt",
            (TranscriptConsentAnswer::Agreed, false) => "agreed",
            (TranscriptConsentAnswer::Refused, true) => "abgelehnt",
            (TranscriptConsentAnswer::Refused, false) => "declined",
        };
        match consent.way {
            Some(TranscriptConsentWay::Spoken) => format!(
                "{} · {answer} ({})",
                consent.display_name,
                self.transcript_consent_spoken_label()
            ),
            _ => format!("{} · {answer}", consent.display_name),
        }
    }
}
