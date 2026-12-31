//! Sentences and button labels of voice messages.

use super::*;
use crate::controller::voice_message::VoiceButton;

impl HubController {
    fn voice_copy(&self, german: &'static str, english: &'static str) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => german,
            InterfaceLanguage::English => english,
        }
    }

    /// The microphone of the composer.
    pub fn voice_record_label(&self) -> &'static str {
        self.voice_copy("Sprachnachricht aufnehmen", "Record a voice message")
    }

    pub fn voice_stop_label(&self) -> &'static str {
        self.voice_copy("Stopp", "Stop")
    }

    pub fn voice_again_label(&self) -> &'static str {
        self.voice_copy("Neu aufnehmen", "Record again")
    }

    pub fn voice_finishing_text(&self) -> &'static str {
        self.voice_copy("Aufnahme wird gespeichert…", "Saving the recording…")
    }

    pub(in crate::controller) fn voice_no_sound_text(&self) -> &'static str {
        self.voice_copy(
            "Keine Aufnahme: vom Mikrofon kam kein Ton. Prüfe in den Einstellungen, welches Mikrofon gewählt ist.",
            "No recording: the microphone gave no sound. Check in the settings which microphone is chosen.",
        )
    }

    pub(in crate::controller) fn voice_notice_close_label(&self) -> &'static str {
        self.voice_copy("Schliessen", "Close")
    }

    pub(in crate::controller) fn voice_not_playable_text(&self) -> &'static str {
        self.voice_copy("Lässt sich nicht abspielen", "Cannot be played")
    }

    pub(in crate::controller) fn voice_button_label(&self, button: VoiceButton) -> &'static str {
        match button {
            VoiceButton::Play => self.voice_copy("Abspielen", "Play"),
            VoiceButton::Pause => self.voice_copy("Anhalten", "Pause"),
            VoiceButton::Retry => self.voice_copy("Erneut versuchen", "Try again"),
        }
    }
}
