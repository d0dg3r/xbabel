//! Org Call from Conversation via the library CallProvider (fake calling transport in tests).

use std::cell::RefCell;
use std::rc::Rc;

use xbabel_core::{
    AccountId, CallMediaSurface, CallProvider, CallScreenShare, CallState, CallTile, ProviderError,
};

/// Thin calling seam so Hub tests never open a browser or real media.
pub trait OrgCallTransport {
    fn place(&mut self, conversation_id: &str) -> Result<(), ProviderError>;
    fn join_meeting(&mut self, meeting_url: &str) -> Result<(), ProviderError>;
    fn answer(&mut self) -> Result<(), ProviderError>;
    fn reject(&mut self) -> Result<(), ProviderError>;
    fn hangup(&mut self) -> Result<(), ProviderError>;
    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError>;
}

/// Placeholder until a live `calling` transport is wired; Hub shows the error (no page bridge).
#[derive(Debug, Default, Clone, Copy)]
pub struct UnconnectedOrgCallTransport;

impl OrgCallTransport for UnconnectedOrgCallTransport {
    fn place(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(ProviderError::new("calling transport nicht verbunden"))
    }

    fn join_meeting(&mut self, _meeting_url: &str) -> Result<(), ProviderError> {
        Err(ProviderError::new("calling transport nicht verbunden"))
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::new("calling transport nicht verbunden"))
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::new("calling transport nicht verbunden"))
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::new("calling transport nicht verbunden"))
    }

    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Err(ProviderError::new("calling transport nicht verbunden"))
    }
}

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
        self.log
            .borrow_mut()
            .push(format!("join:{meeting_url}"));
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
}

/// Org CallProvider backed by a calling transport (fake in tests).
#[derive(Debug)]
pub struct TeamsOrgLibraryCall<T> {
    account_id: AccountId,
    transport: T,
    state: Option<CallState>,
    muted: bool,
    media_fixture: Option<CallMediaSurface>,
}

impl<T> TeamsOrgLibraryCall<T> {
    /// Connected Org CallProvider with no active Call.
    pub fn connected(account_id: AccountId, transport: T) -> Self {
        Self {
            account_id,
            transport,
            state: None,
            muted: false,
            media_fixture: None,
        }
    }

    /// Fixture tiles and shared screen for headless Hub Call surface tests.
    pub fn with_media_fixture(
        mut self,
        tiles: Vec<CallTile>,
        shared_screen: Option<CallScreenShare>,
    ) -> Self {
        self.media_fixture = Some(CallMediaSurface {
            tiles,
            shared_screen,
        });
        self
    }

    /// Local microphone mute flag observed by the Hub Call surface.
    pub fn muted(&self) -> bool {
        self.muted
    }

    /// Signal an inbound Call so the Hub Call surface can answer or reject.
    pub fn ring_incoming(&mut self) {
        self.state = Some(CallState::RingingIncoming);
    }
}

impl<T: OrgCallTransport> CallProvider for TeamsOrgLibraryCall<T> {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        self.state
    }

    fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        if matches!(
            self.state,
            Some(CallState::Connected | CallState::Dialing | CallState::RingingIncoming)
        ) {
            return Err(ProviderError::new(
                "bereits ein aktiver Call auf diesem Konto",
            ));
        }
        self.transport.place(conversation_id)?;
        self.state = Some(CallState::Connected);
        self.muted = false;
        Ok(())
    }

    fn join_meeting(&mut self, meeting_url: &str) -> Result<(), ProviderError> {
        if matches!(
            self.state,
            Some(CallState::Connected | CallState::Dialing | CallState::RingingIncoming)
        ) {
            return Err(ProviderError::new(
                "bereits ein aktiver Call auf diesem Konto",
            ));
        }
        self.transport.join_meeting(meeting_url)?;
        self.state = Some(CallState::Connected);
        self.muted = false;
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        self.transport.answer()?;
        self.state = Some(CallState::Connected);
        self.muted = false;
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        self.transport.reject()?;
        self.state = Some(CallState::Ended);
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.transport.hangup()?;
        self.state = Some(CallState::Ended);
        self.muted = false;
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        self.transport.set_muted(muted)?;
        self.muted = muted;
        Ok(())
    }

    fn call_media(&self) -> Option<CallMediaSurface> {
        if self.state == Some(CallState::Connected) {
            self.media_fixture.clone()
        } else {
            None
        }
    }
}
