//! Hybrid calling & embedded Chromium `MeetingStage` routing boundaries (ADR-0003).

pub mod cdp;
pub mod chromium;
pub mod reminders;
mod saved_tabs;

use xbabel_core::{AccountId, ContextKind, MeetingLink, MeetingPlatform, ProviderError};

/// Determines whether a meeting runs on native Rust WebRTC/RTP or the embedded Chromium `MeetingStage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageRoute {
    NativeCall,
    EmbeddedChromium,
}

/// Routes a `MeetingPlatform` according to ADR-0003.
pub fn route_meeting(platform: MeetingPlatform) -> StageRoute {
    match platform {
        MeetingPlatform::Teams | MeetingPlatform::Sip => StageRoute::NativeCall,
        MeetingPlatform::Jitsi
        | MeetingPlatform::GoogleMeet
        | MeetingPlatform::Zoom
        | MeetingPlatform::NextcloudTalk
        | MeetingPlatform::BigBlueButton => StageRoute::EmbeddedChromium,
    }
}

/// Lifecycle handle for an active embedded `MeetingStage`.
pub trait MeetingStageController {
    fn open_stage(
        &mut self,
        account_id: &AccountId,
        link: &MeetingLink,
    ) -> Result<(), ProviderError>;

    /// Opens a meeting stage partitioned for `context` (Work vs Personal) when applicable.
    fn open_stage_in_context(
        &mut self,
        account_id: &AccountId,
        context: ContextKind,
        link: &MeetingLink,
        talk_base_url: Option<&str>,
    ) -> Result<(), ProviderError> {
        let _ = (context, talk_base_url);
        self.open_stage(account_id, link)
    }

    /// Shows `link` inside the Chromium that already serves this Account. Does not start a second process.
    fn show_borrowed_session(
        &mut self,
        _account_id: &AccountId,
        _context: ContextKind,
        _link: &MeetingLink,
        _devtools: xbabel_core::cdp_pipe::DevtoolsId,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::new(
            "Die laufende Session kann nicht im Meeting-Fenster gezeigt werden",
        ))
    }

    /// Navigates the borrowed Session back to the Teams client. The process stays up.
    fn return_borrowed_session(&mut self, _return_url: &str) -> Result<(), ProviderError> {
        self.close_stage()
    }

    /// Best-effort microphone mute toggle for the currently active MeetingStage.
    fn toggle_mute(&mut self) -> Result<String, ProviderError>;

    fn close_stage(&mut self) -> Result<(), ProviderError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_native_and_embedded_platforms_per_adr_0003() {
        assert_eq!(
            route_meeting(MeetingPlatform::Teams),
            StageRoute::NativeCall
        );
        assert_eq!(route_meeting(MeetingPlatform::Sip), StageRoute::NativeCall);
        assert_eq!(
            route_meeting(MeetingPlatform::GoogleMeet),
            StageRoute::EmbeddedChromium
        );
        assert_eq!(
            route_meeting(MeetingPlatform::Jitsi),
            StageRoute::EmbeddedChromium
        );
        assert_eq!(
            route_meeting(MeetingPlatform::Zoom),
            StageRoute::EmbeddedChromium
        );
    }
}
