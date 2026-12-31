//! In-call **Hub** commands mapped onto the Teams Org engine.

use super::*;

/// Map an in-call `xbabel_core::CallCommand` into `calling::CallCommand`.
pub fn to_calling_command(command: &CallCommand) -> Option<calling::CallCommand> {
    match command {
        CallCommand::SetMuted(true) => Some(calling::CallCommand::Mute(calling::MuteCommand::Mute)),
        CallCommand::SetMuted(false) => {
            Some(calling::CallCommand::Mute(calling::MuteCommand::Unmute))
        }
        CallCommand::ToggleMute => Some(calling::CallCommand::Mute(calling::MuteCommand::Toggle)),
        CallCommand::SetMicSettings(settings) => Some(calling::CallCommand::SetMicSettings(
            to_calling_mic_settings(*settings),
        )),
        CallCommand::SelectInput(choice) => Some(calling::CallCommand::SelectInput(
            to_calling_device_choice(choice),
        )),
        CallCommand::SelectOutput(choice) => Some(calling::CallCommand::SelectOutput(
            to_calling_device_choice(choice),
        )),
        CallCommand::SetSpeakerVolume(percent) => {
            Some(calling::CallCommand::SetSpeakerVolume(*percent))
        }
        CallCommand::RefreshDevices => Some(calling::CallCommand::RefreshDevices),
        CallCommand::SetCamera(on) => Some(calling::CallCommand::SetCamera(*on)),
        CallCommand::SelectCamera(choice) => Some(calling::CallCommand::SelectCamera(
            to_calling_device_choice(choice),
        )),
        CallCommand::StartPortalShare(kind) => Some(calling::CallCommand::StartPortalShare(
            to_calling_share_kind(*kind),
        )),
        CallCommand::StartShare(source) => Some(calling::CallCommand::StartShare(
            to_calling_share_source(source),
        )),
        CallCommand::StopShare => Some(calling::CallCommand::StopShare),
        CallCommand::SetShareSound(enabled) => {
            if cfg!(target_os = "linux") && *enabled {
                None
            } else {
                Some(calling::CallCommand::SetShareSound(*enabled))
            }
        }
        CallCommand::Hangup => Some(calling::CallCommand::Hangup),
        CallCommand::EndMeeting => Some(calling::CallCommand::EndMeeting),
        CallCommand::Admit { participant_id } => Some(calling::CallCommand::Admit {
            mri: participant_id.clone(),
        }),
        CallCommand::AdmitAll => Some(calling::CallCommand::AdmitAll),
        CallCommand::StartMeetingTimer(duration_ms) => Some(calling::CallCommand::MeetingTimer(
            calling::MeetingTimerAction::Start {
                duration_ms: *duration_ms,
            },
        )),
        CallCommand::CancelMeetingTimer => Some(calling::CallCommand::MeetingTimer(
            calling::MeetingTimerAction::Cancel,
        )),
        CallCommand::Hold(on) => Some(calling::CallCommand::Hold(*on)),
        CallCommand::RecordingConsent => Some(calling::CallCommand::ConsentToRecording),
        CallCommand::Dial { .. }
        | CallCommand::Answer { .. }
        | CallCommand::Decline { .. }
        // The bridge maps it: it depends on the widths sent before.
        | CallCommand::SetTileWidths(_)
        // The bridge keeps it for the **Call**.
        | CallCommand::SetRoomSound(_)
        // The bridge moves and merges its own two **Call**s.
        | CallCommand::KeepHeldCall
        | CallCommand::TakeBackHeldCall
        | CallCommand::MergeHeldCall { .. }
        | CallCommand::ListCameras
        | CallCommand::RefreshShareSources => None,
    }
}
