//! Personal audio and video Call from a 1:1 Conversation (fake transport in tests).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use chatsvc::personal::PersonalOperation;
use xbabel_core::{
    AccountId, CallEvent, CallProgress, CallProvider, CallStartMedia, CallState, ProviderError,
};

use crate::personal_chat::personal_not_researched;

/// Thin Personal calling seam so tests never open a browser or real media.
pub trait PersonalCallTransport {
    fn place(&mut self, conversation_id: &str) -> Result<(), ProviderError>;

    /// Audio and video starts are different transport operations.
    fn place_with_media(
        &mut self,
        conversation_id: &str,
        _media: CallStartMedia,
    ) -> Result<(), ProviderError> {
        self.place(conversation_id)
    }

    /// True after the transport reports the remote side answered.
    fn remote_connected(&self) -> bool {
        false
    }
}

/// Gate transport: audio place stays unresearched until a real transport is attached.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnconnectedPersonalCallTransport;

impl PersonalCallTransport for UnconnectedPersonalCallTransport {
    fn place(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }
}

/// Records Personal audio and video place for Provider tests. No tokens or passwords.
#[derive(Debug, Clone)]
pub struct FakePersonalCallTransport {
    log: Rc<RefCell<Vec<String>>>,
    answered: Rc<Cell<bool>>,
}

impl FakePersonalCallTransport {
    pub fn recording(log: Rc<RefCell<Vec<String>>>) -> Self {
        Self {
            log,
            answered: Rc::new(Cell::new(false)),
        }
    }

    /// Shared flag left false by `place` until the remote side answers.
    pub fn remote_answered(&self) -> Rc<Cell<bool>> {
        Rc::clone(&self.answered)
    }
}

impl PersonalCallTransport for FakePersonalCallTransport {
    fn place(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.log
            .borrow_mut()
            .push(format!("place:{conversation_id}"));
        Ok(())
    }

    fn remote_connected(&self) -> bool {
        self.answered.get()
    }

    fn place_with_media(
        &mut self,
        conversation_id: &str,
        media: CallStartMedia,
    ) -> Result<(), ProviderError> {
        match media {
            CallStartMedia::Audio => self.place(conversation_id),
            CallStartMedia::Video => {
                self.log
                    .borrow_mut()
                    .push(format!("video:{conversation_id}"));
                Ok(())
            }
        }
    }
}

/// Personal CallProvider. `new` stays on the CallSignalling gate; `connected` places audio.
#[derive(Debug, Clone)]
pub struct TeamsPersonalLibraryCall<T = UnconnectedPersonalCallTransport> {
    account_id: AccountId,
    transport: T,
    audio_ready: bool,
    state: Option<CallState>,
    events: Vec<CallEvent>,
}

impl TeamsPersonalLibraryCall<UnconnectedPersonalCallTransport> {
    pub fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            transport: UnconnectedPersonalCallTransport,
            audio_ready: false,
            state: None,
            events: Vec::new(),
        }
    }
}

impl<T> TeamsPersonalLibraryCall<T> {
    /// Personal CallProvider with an audio transport and no active Call.
    pub fn connected(account_id: AccountId, transport: T) -> Self {
        Self {
            account_id,
            transport,
            audio_ready: true,
            state: None,
            events: Vec::new(),
        }
    }
}

impl<T: PersonalCallTransport> CallProvider for TeamsPersonalLibraryCall<T> {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        if self.state == Some(CallState::Dialing) && self.transport.remote_connected() {
            Some(CallState::Connected)
        } else {
            self.state
        }
    }

    fn audio_call_ready(&self) -> bool {
        self.audio_ready
    }

    fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.place_call_with_media(conversation_id, CallStartMedia::Audio)
    }

    fn place_call_with_media(
        &mut self,
        conversation_id: &str,
        media: CallStartMedia,
    ) -> Result<(), ProviderError> {
        if !self.audio_ready {
            return Err(call_signalling_gate());
        }
        self.transport.place_with_media(conversation_id, media)?;
        self.state = Some(CallState::Dialing);
        self.events.push(CallEvent::Progress(CallProgress::Calling));
        self.events.push(CallEvent::Progress(CallProgress::Ringing));
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }

    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }

    fn join_meeting(&mut self, _meeting_url: &str) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }

    fn drain_call_events(&mut self) -> Vec<CallEvent> {
        if self.state == Some(CallState::Dialing) && self.transport.remote_connected() {
            self.state = Some(CallState::Connected);
            self.events.push(CallEvent::State(CallState::Connected));
        }
        std::mem::take(&mut self.events)
    }
}

fn call_signalling_gate() -> ProviderError {
    personal_not_researched(PersonalOperation::CallSignalling)
}
