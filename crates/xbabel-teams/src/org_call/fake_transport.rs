//! The recording Org Call transport for provider tests.

use super::*;

/// Records Org Call signalling for provider tests.
#[derive(Debug, Clone)]
pub struct FakeOrgCallTransport {
    log: Rc<RefCell<Vec<String>>>,
    fail_with: Option<String>,
}

impl FakeOrgCallTransport {
    pub fn recording(log: Rc<RefCell<Vec<String>>>) -> Self {
        Self {
            log,
            fail_with: None,
        }
    }

    /// Every signalling call fails with the given Hub-visible message (no page-bridge fallback).
    pub fn failing(message: impl Into<String>) -> Self {
        Self {
            log: Rc::new(RefCell::new(Vec::new())),
            fail_with: Some(message.into()),
        }
    }
}

impl OrgCallTransport for FakeOrgCallTransport {
    fn place(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log
            .borrow_mut()
            .push(format!("place:{conversation_id}"));
        Ok(())
    }

    fn join_meeting(&mut self, meeting_url: &str) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push(format!("join:{meeting_url}"));
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("answer".into());
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("reject".into());
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("hangup".into());
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push(format!("mute:{muted}"));
        Ok(())
    }

    fn set_mic_settings(&mut self, settings: &MicSettings) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        let noise = match settings.noise_suppression {
            NoiseSuppression::Auto => "auto",
            NoiseSuppression::Low => "low",
            NoiseSuppression::Off => "off",
        };
        self.log
            .borrow_mut()
            .push(format!("set_mic_settings:{noise}:{}", settings.music_mode));
        Ok(())
    }

    fn select_input(&mut self, choice: &DeviceChoice) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        let label = match choice {
            DeviceChoice::SystemDefault => "default",
            DeviceChoice::Device(key) => key.as_str(),
        };
        self.log.borrow_mut().push(format!("select_input:{label}"));
        Ok(())
    }

    fn select_output(&mut self, choice: &DeviceChoice) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        let label = match choice {
            DeviceChoice::SystemDefault => "default",
            DeviceChoice::Device(key) => key.as_str(),
        };
        self.log.borrow_mut().push(format!("select_output:{label}"));
        Ok(())
    }

    fn refresh_devices(&mut self) -> Result<DeviceLists, ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("refresh_devices".into());
        Ok(DeviceLists::default())
    }

    fn set_camera(&mut self, enabled: bool) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push(format!("camera:{enabled}"));
        Ok(())
    }

    fn select_camera(&mut self, choice: &DeviceChoice) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        let label = match choice {
            DeviceChoice::SystemDefault => "default",
            DeviceChoice::Device(key) => key.as_str(),
        };
        self.log.borrow_mut().push(format!("select_camera:{label}"));
        Ok(())
    }

    fn list_cameras(&mut self) -> Result<Vec<CameraDevice>, ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("list_cameras".into());
        Ok(Vec::new())
    }

    fn list_share_sources(&mut self) -> Result<Vec<ShareSource>, ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("list_share_sources".into());
        Ok(Vec::new())
    }

    fn start_portal_share(&mut self, kind: ShareKind) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        let tag = match kind {
            ShareKind::Screen => "screen",
            ShareKind::Window => "window",
        };
        self.log
            .borrow_mut()
            .push(format!("start_portal_share:{tag}"));
        Ok(())
    }

    fn start_share(&mut self, source: &ShareSource) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log
            .borrow_mut()
            .push(format!("start_share:{}:{}", source.id, source.title));
        Ok(())
    }

    fn stop_share(&mut self) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("stop_share".into());
        Ok(())
    }

    fn set_share_sound(&mut self, enabled: bool) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log
            .borrow_mut()
            .push(format!("set_share_sound:{enabled}"));
        Ok(())
    }

    fn admit(&mut self, participant_id: Option<&str>) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push(match participant_id {
            Some(id) => format!("admit:{id}"),
            None => "admit-all".into(),
        });
        Ok(())
    }

    fn set_room_sound(&mut self, room: bool) -> Result<(), ProviderError> {
        self.log.borrow_mut().push(format!("room-sound:{room}"));
        Ok(())
    }

    fn set_speaker_volume(&mut self, percent: u8) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log
            .borrow_mut()
            .push(format!("speaker-volume:{percent}"));
        Ok(())
    }

    fn set_tile_widths(&mut self, tiles: &[ParticipantTile]) -> Result<(), ProviderError> {
        let tiles: Vec<String> = tiles
            .iter()
            .map(|tile| format!("{}={}", tile.participant_id, tile.width))
            .collect();
        self.log
            .borrow_mut()
            .push(format!("tile-widths:{}", tiles.join(",")));
        Ok(())
    }

    fn keep_held_call(&mut self) -> Result<(), ProviderError> {
        self.log.borrow_mut().push("keep-held".into());
        Ok(())
    }

    fn take_back_held_call(&mut self) -> Result<(), ProviderError> {
        self.log.borrow_mut().push("take-back-held".into());
        Ok(())
    }

    fn merge_held_call(
        &mut self,
        held: &Participant,
        live: Option<&Participant>,
    ) -> Result<(), ProviderError> {
        let live = live.map_or("-", |live| live.id.as_str());
        self.log
            .borrow_mut()
            .push(format!("merge-held:{}:{live}", held.id));
        Ok(())
    }

    fn run_meeting_timer(&mut self, duration_ms: Option<u64>) -> Result<(), ProviderError> {
        self.log.borrow_mut().push(match duration_ms {
            Some(duration_ms) => format!("meeting-timer:{duration_ms}"),
            None => "meeting-timer:cancel".into(),
        });
        Ok(())
    }

    fn hold(&mut self, on: bool) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push(format!("hold:{on}"));
        Ok(())
    }

    fn consent_to_recording(&mut self) -> Result<(), ProviderError> {
        if let Some(message) = &self.fail_with {
            return Err(ProviderError::new(message.clone()));
        }
        self.log.borrow_mut().push("recording-consent".into());
        Ok(())
    }
}
