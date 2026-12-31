//! Visible copy of the **Call** cockpit's companion widgets.

use super::*;
use crate::controller::call_notice::Capture;
use xbabel_core::{ParticipantOrigin, TurnedOffForMe};

impl HubController {
    /// The name of the calendar companion widget, on its pill and in its panel title.
    pub(crate) fn call_cockpit_calendar_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kalender",
            InterfaceLanguage::English => "Calendar",
        }
    }

    /// The user talks while the microphone is muted.
    pub(crate) fn call_speaking_while_muted_line(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Du sprichst, aber dein Mikrofon ist stumm",
            InterfaceLanguage::English => "You are speaking, but your microphone is muted",
        }
    }

    /// Someone else muted the user. The service does not say who.
    pub(crate) fn call_muted_by_someone_line(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Jemand hat dich stummgeschaltet",
            InterfaceLanguage::English => "Someone muted you",
        }
    }

    /// The organizer turned `what` off for the user.
    pub(crate) fn call_turned_off_line(&self, what: TurnedOffForMe) -> &'static str {
        let german = self.interface_language == InterfaceLanguage::German;
        match (what.microphone, what.camera, german) {
            (true, true, true) => {
                "Der Organisator hat dein Mikrofon und deine Kamera ausgeschaltet. Du kannst sie nicht einschalten."
            }
            (true, true, false) => {
                "The organizer turned off your microphone and camera. You cannot turn them on."
            }
            (true, false, true) => {
                "Der Organisator hat dein Mikrofon ausgeschaltet. Du kannst es nicht einschalten."
            }
            (true, false, false) => {
                "The organizer turned off your microphone. You cannot turn it on."
            }
            (false, _, true) => {
                "Der Organisator hat deine Kamera ausgeschaltet. Du kannst sie nicht einschalten."
            }
            (false, _, false) => "The organizer turned off your camera. You cannot turn it on.",
        }
    }

    /// The user may turn `what` on again; it stays off until then.
    pub(crate) fn call_allowed_again_line(&self, what: TurnedOffForMe) -> &'static str {
        let german = self.interface_language == InterfaceLanguage::German;
        match (what.microphone, what.camera, german) {
            (true, true, true) => {
                "Du darfst Mikrofon und Kamera wieder benutzen. Beide sind noch aus."
            }
            (true, true, false) => {
                "You can use your microphone and camera again. Both are still off."
            }
            (true, false, true) => "Du darfst wieder sprechen. Dein Mikrofon ist noch stumm.",
            (true, false, false) => "You can speak again. Your microphone is still muted.",
            (false, _, true) => "Du darfst deine Kamera wieder benutzen. Sie ist noch aus.",
            (false, _, false) => "You can use your camera again. It is still off.",
        }
    }

    /// On the mute button while the organizer turned the microphone off.
    pub(crate) fn call_microphone_turned_off_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Mikrofon vom Organisator ausgeschaltet",
            InterfaceLanguage::English => "Microphone turned off by the organizer",
        }
    }

    /// On the camera button while the organizer turned the camera off.
    pub(crate) fn call_camera_turned_off_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kamera vom Organisator ausgeschaltet",
            InterfaceLanguage::English => "Camera turned off by the organizer",
        }
    }

    /// The mark behind the name of a **Participant** from somewhere else.
    pub(crate) fn call_origin_mark(&self, origin: ParticipantOrigin) -> Option<&'static str> {
        let german = self.interface_language == InterfaceLanguage::German;
        match (origin, german) {
            (ParticipantOrigin::OwnOrganization, _) => None,
            (ParticipantOrigin::External, true) => Some("Extern"),
            (ParticipantOrigin::External, false) => Some("External"),
            (ParticipantOrigin::Guest, true) => Some("Gast"),
            (ParticipantOrigin::Guest, false) => Some("Guest"),
            (ParticipantOrigin::Unverified, true) => Some("Nicht verifiziert"),
            (ParticipantOrigin::Unverified, false) => Some("Unverified"),
        }
    }

    /// Everybody else left the meeting; `minutes` are left to answer.
    pub(crate) fn call_alone_line(&self, minutes: u64) -> String {
        match (self.interface_language, minutes) {
            (InterfaceLanguage::German, 0 | 1) => {
                "Du bist allein in dieser Besprechung. Ohne Antwort legt xbabel in einer Minute auf."
                    .into()
            }
            (InterfaceLanguage::German, _) => format!(
                "Du bist allein in dieser Besprechung. Ohne Antwort legt xbabel in {minutes} Minuten auf."
            ),
            (InterfaceLanguage::English, 0 | 1) => {
                "You are the only one left in this meeting. Without an answer xbabel hangs up in a minute."
                    .into()
            }
            (InterfaceLanguage::English, _) => format!(
                "You are the only one left in this meeting. Without an answer xbabel hangs up in {minutes} minutes."
            ),
        }
    }

    /// The answer that keeps the user in the meeting.
    pub(crate) fn call_alone_stay_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Bleiben",
            InterfaceLanguage::English => "Stay",
        }
    }

    /// Joins while the room has its own microphone and speaker.
    pub fn call_join_with_room_sound_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Mit Ton des Raums beitreten",
            InterfaceLanguage::English => "Join with room sound",
        }
    }

    /// While the room has the sound.
    pub(crate) fn call_room_sound_line(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Der Ton kommt vom Raum. Dieser Computer ist stumm und spielt nichts ab."
            }
            InterfaceLanguage::English => {
                "The sound comes from the room. This computer is muted and plays nothing."
            }
        }
    }

    pub(crate) fn call_use_computer_sound_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Ton dieses Computers benutzen",
            InterfaceLanguage::English => "Use the sound of this computer",
        }
    }

    /// Any other meeting would open the microphone of this computer.
    pub(crate) fn call_room_sound_needs_teams(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Ton des Raums gibt es nur für Teams-Besprechungen mit einem Arbeitskonto."
            }
            InterfaceLanguage::English => {
                "Room sound works only for Teams meetings with a work account."
            }
        }
    }

    /// Shown once after the **Hub** hung up because nobody answered.
    pub(crate) fn call_alone_left_notice(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Du warst allein in der Besprechung. xbabel hat aufgelegt."
            }
            InterfaceLanguage::English => "You were alone in the meeting. xbabel hung up.",
        }
    }

    /// Who started the recording or transcription; without a name only that it started.
    pub(crate) fn call_capture_started_line(&self, capture: Capture, name: Option<&str>) -> String {
        let german = self.interface_language == InterfaceLanguage::German;
        let what = match (capture, german) {
            (Capture::Recording, true) => "Aufzeichnung",
            (Capture::Transcription, true) => "Transkription",
            (Capture::Both, true) => "Aufzeichnung und Transkription",
            (Capture::Recording, false) => "recording",
            (Capture::Transcription, false) => "transcription",
            (Capture::Both, false) => "recording and transcription",
        };
        let both = capture == Capture::Both;
        match (name, german) {
            (Some(name), true) if both => format!("{name} hat {what} gestartet"),
            (Some(name), true) => format!("{name} hat die {what} gestartet"),
            (Some(name), false) => format!("{name} started the {what}"),
            (None, true) if both => format!("{what} wurden gestartet"),
            (None, true) => format!("Die {what} wurde gestartet"),
            (None, false) if both => format!("The {what} were started"),
            (None, false) => format!("The {what} was started"),
        }
    }

    /// The button that closes the notice bar.
    pub(crate) fn call_notice_dismiss_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Schliessen",
            InterfaceLanguage::English => "Close",
        }
    }

    /// Size, frame rate and bit rate of the video this computer sends, behind the other values.
    pub(crate) fn call_own_video_suffix(&self, health: &xbabel_core::CallHealth) -> String {
        let Some(video) = health.own_video else {
            return String::new();
        };
        let whose = match self.interface_language {
            InterfaceLanguage::German => "Dein Video",
            InterfaceLanguage::English => "Your video",
        };
        format!(
            " · {whose} {}×{}, {} fps, {} kbit/s",
            video.width, video.height, video.frames_per_second, video.kilobits_per_second
        )
    }

    /// Heading of the volume row in the audio menu.
    pub(crate) fn call_volume_heading(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Lautstärke",
            InterfaceLanguage::English => "Volume",
        }
    }

    /// The button that mutes the speaker of the **Call**, or brings its volume back.
    pub(crate) fn call_speaker_mute_label(&self, muted: bool) -> &'static str {
        match (self.interface_language, muted) {
            (InterfaceLanguage::German, false) => "Lautsprecher aus",
            (InterfaceLanguage::German, true) => "Lautsprecher an",
            (InterfaceLanguage::English, false) => "Mute speaker",
            (InterfaceLanguage::English, true) => "Unmute speaker",
        }
    }

    /// The **Call** on **Hold** while another one is live.
    pub(crate) fn held_call_title(&self, title: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Gehalten: {title}"),
            InterfaceLanguage::English => format!("On hold: {title}"),
        }
    }

    /// The button that makes one **Call** of the held and the live one.
    pub(crate) fn held_call_merge_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Anrufe zusammenlegen",
            InterfaceLanguage::English => "Merge calls",
        }
    }

    pub(crate) fn held_call_merging_line(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Wird zusammengelegt …",
            InterfaceLanguage::English => "Merging …",
        }
    }

    pub(crate) fn held_call_merge_failed_line(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Zusammenlegen hat nicht geklappt. Beide Anrufe laufen weiter."
            }
            InterfaceLanguage::English => "The calls could not be merged. Both go on.",
        }
    }

    /// Heading of the **MeetingTimer**.
    pub(crate) fn call_timer_heading(&self) -> &'static str {
        "Timer"
    }

    /// The **MeetingTimer** stands still.
    pub(crate) fn call_timer_paused_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Pausiert",
            InterfaceLanguage::English => "Paused",
        }
    }

    /// The button that ends the **MeetingTimer** for everybody.
    pub(crate) fn call_timer_cancel_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Timer abbrechen",
            InterfaceLanguage::English => "Cancel timer",
        }
    }

    /// One length of a new **MeetingTimer**.
    pub(crate) fn call_timer_minutes_label(&self, minutes: u64) -> String {
        format!("{minutes} min")
    }

    /// Teams refused a change of the **MeetingTimer**.
    pub(crate) fn call_timer_failed_line(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Der Timer liess sich nicht ändern",
            InterfaceLanguage::English => "The timer could not be changed",
        }
    }

    /// Local **Hold** of a connected 1:1 **Call**.
    pub(crate) fn call_hold_local_status(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Gehalten",
            InterfaceLanguage::English => "On hold",
        }
    }

    /// The other side holds the connected 1:1 **Call**.
    pub(crate) fn call_hold_remote_status(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Die Gegenseite hält",
            InterfaceLanguage::English => "The other side is holding",
        }
    }

    /// Dock label that places **Hold**.
    pub(crate) fn call_hold_hold_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Halten",
            InterfaceLanguage::English => "Hold",
        }
    }

    /// Dock label that resumes a local **Hold**.
    pub(crate) fn call_hold_resume_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Fortsetzen",
            InterfaceLanguage::English => "Resume",
        }
    }

    /// The cockpit line when **Hold** did not take.
    pub(crate) fn call_hold_failed_line(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Halten fehlgeschlagen",
            InterfaceLanguage::English => "Hold failed",
        }
    }

    /// The cockpit line when resume did not take.
    pub(crate) fn call_resume_failed_line(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Fortsetzen fehlgeschlagen",
            InterfaceLanguage::English => "Resume failed",
        }
    }

    /// This **Account** waits in the meeting **Lobby**.
    pub(crate) fn call_lobby_wait_title(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Warten auf einen Moderator",
            InterfaceLanguage::English => "Waiting for a moderator",
        }
    }

    /// The **Lobby** bar line when «Zulassen» did not take.
    pub(crate) fn call_lobby_admit_failed_line(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Zulassen fehlgeschlagen",
            InterfaceLanguage::English => "Admit failed",
        }
    }

    /// The **Lobby** bar line when «Alle zulassen» did not take.
    pub(crate) fn call_lobby_admit_all_failed_line(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Alle zulassen fehlgeschlagen",
            InterfaceLanguage::English => "Admit all failed",
        }
    }

    /// Strip label that gives **RecordingConsent**.
    pub(crate) fn recording_consent_agree_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Zustimmen",
            InterfaceLanguage::English => "Agree",
        }
    }

    /// The strip line when **RecordingConsent** did not take.
    pub(crate) fn recording_consent_failed_line(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Zustimmen fehlgeschlagen",
            InterfaceLanguage::English => "Agree failed",
        }
    }

    /// The strip line when unmute or camera needs **RecordingConsent** first.
    pub(crate) fn recording_consent_first_line(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Zuerst zustimmen",
            InterfaceLanguage::English => "Consent first",
        }
    }

    /// Hint while the Teams cloud recording of the live **Call** runs.
    pub(crate) fn recording_running_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Aufzeichnung",
            InterfaceLanguage::English => "Recording",
        }
    }

    /// Title of the **CallReport** card on **Calls**.
    pub(crate) fn call_report_title(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Anrufbericht",
            InterfaceLanguage::English => "Call report",
        }
    }

    /// Codec row of the **CallReport** card.
    pub(crate) fn call_report_codec_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Codec",
            InterfaceLanguage::English => "Codec",
        }
    }

    /// Bitrate row of the **CallReport** card.
    pub(crate) fn call_report_bitrate_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Bitrate",
            InterfaceLanguage::English => "Bitrate",
        }
    }

    /// Loss row of the **CallReport** card.
    pub(crate) fn call_report_loss_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Verlust",
            InterfaceLanguage::English => "Loss",
        }
    }

    /// Dropouts row of the **CallReport** card.
    pub(crate) fn call_report_dropouts_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Aussetzer",
            InterfaceLanguage::English => "Dropouts",
        }
    }

    /// Close the **CallReport** card.
    pub(crate) fn call_report_close_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Schliessen",
            InterfaceLanguage::English => "Close",
        }
    }

    /// Who presents, and what starting a share now does. `None` when the name is not known.
    pub(crate) fn call_share_question_detail(
        &self,
        name: Option<&str>,
        content: Option<&xbabel_core::PresentedContent>,
    ) -> String {
        match (self.interface_language, content) {
            (InterfaceLanguage::German, None) => format!(
                "{} präsentiert gerade. Wenn du jetzt teilst, endet diese Präsentation.",
                name.unwrap_or("Jemand")
            ),
            (InterfaceLanguage::English, None) => format!(
                "{} is presenting. If you share now, that presentation ends.",
                name.unwrap_or("Somebody")
            ),
            (InterfaceLanguage::German, Some(content)) => {
                let what = if content.whiteboard {
                    "ein Whiteboard".to_owned()
                } else {
                    format!("«{}»", content.title)
                };
                let name = name.unwrap_or("Jemand");
                format!("{name} zeigt gerade {what}. Wenn du jetzt teilst, endet das.")
            }
            (InterfaceLanguage::English, Some(content)) => {
                let what = if content.whiteboard {
                    "a whiteboard".to_owned()
                } else {
                    format!("“{}”", content.title)
                };
                let name = name.unwrap_or("Somebody");
                format!("{name} is showing {what}. If you share now, that ends.")
            }
        }
    }

    /// Start the share that ends the presentation of another **Participant**.
    pub(crate) fn call_share_question_confirm_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Stattdessen präsentieren",
            InterfaceLanguage::English => "Present instead",
        }
    }

    /// Leave the presentation of the other **Participant** alone.
    pub(crate) fn call_share_question_cancel_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Abbrechen",
            InterfaceLanguage::English => "Cancel",
        }
    }
}
