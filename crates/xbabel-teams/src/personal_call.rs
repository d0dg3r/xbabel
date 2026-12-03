//! Personal audio and video Call from a 1:1 Conversation.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use chatsvc::messages::MessageTransport;
use chatsvc::personal::{PersonalCookieTransport, PersonalOperation};
use session::Request;
use xbabel_core::{
    AccountId, CallEvent, CallProgress, CallProvider, CallStartMedia, CallState, ProviderError,
};

pub use calling::personal_turn::PersonalTurnGrant;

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

    /// Accept a ringing Personal Call.
    fn answer(&mut self) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }

    /// Accept with audio or with the camera on.
    fn answer_with_media(&mut self, media: CallStartMedia) -> Result<(), ProviderError> {
        match media {
            CallStartMedia::Audio => self.answer(),
            CallStartMedia::Video => Err(call_signalling_gate()),
        }
    }

    /// Decline a ringing Personal Call.
    fn reject(&mut self) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }

    /// Leave a connected Personal Call.
    fn hangup(&mut self) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }

    /// Mute or unmute the local microphone.
    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }

    /// Report an inbound ring. The log is the ring id only.
    fn ring(&mut self, _offer: &xbabel_core::IncomingCallOffer) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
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

/// Personal 1:1 signalling on the Skype flightproxy `conv` and `cc` routes.
/// The log is those URLs. Org `epconv` is not used. No tokens or passwords.
#[derive(Debug, Clone)]
pub struct LivePersonalCallTransport {
    log: Rc<RefCell<Vec<String>>>,
}

impl LivePersonalCallTransport {
    pub fn recording(log: Rc<RefCell<Vec<String>>>) -> Self {
        Self { log }
    }
}

impl PersonalCallTransport for LivePersonalCallTransport {
    fn place(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        for url in calling::personal_signalling::outbound_signalling_urls(conversation_id) {
            self.log.borrow_mut().push(url);
        }
        Ok(())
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

    fn answer(&mut self) -> Result<(), ProviderError> {
        self.log.borrow_mut().push("answer".into());
        Ok(())
    }

    fn answer_with_media(&mut self, media: CallStartMedia) -> Result<(), ProviderError> {
        match media {
            CallStartMedia::Audio => self.answer(),
            CallStartMedia::Video => {
                self.log.borrow_mut().push("answer:video".into());
                Ok(())
            }
        }
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        self.log.borrow_mut().push("reject".into());
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.log.borrow_mut().push("hangup".into());
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        self.log.borrow_mut().push(format!("mute:{muted}"));
        Ok(())
    }

    fn ring(&mut self, offer: &xbabel_core::IncomingCallOffer) -> Result<(), ProviderError> {
        self.log
            .borrow_mut()
            .push(format!("ring:{}", offer.ring_id));
        Ok(())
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

impl<T: PersonalCallTransport> TeamsPersonalLibraryCall<T> {
    /// Queue an inbound Personal Call so the Hub banner can show the caller.
    pub fn ring_incoming(&mut self, offer: xbabel_core::IncomingCallOffer) {
        if !self.audio_ready || self.transport.ring(&offer).is_err() {
            return;
        }
        self.state = Some(CallState::RingingIncoming);
        self.events.push(CallEvent::IncomingRing(offer));
    }

    fn take_incoming_offer(&mut self) -> Option<xbabel_core::IncomingCallOffer> {
        let idx = self
            .events
            .iter()
            .position(|event| matches!(event, CallEvent::IncomingRing(_)))?;
        match self.events.remove(idx) {
            CallEvent::IncomingRing(offer) => Some(offer),
            other => {
                self.events.insert(idx, other);
                None
            }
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
        if !self.audio_ready {
            return Err(call_signalling_gate());
        }
        self.transport.answer()?;
        self.state = Some(CallState::Connected);
        Ok(())
    }

    fn answer_with_media(&mut self, media: CallStartMedia) -> Result<(), ProviderError> {
        if !self.audio_ready {
            return Err(call_signalling_gate());
        }
        self.transport.answer_with_media(media)?;
        self.state = Some(CallState::Connected);
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        if !self.audio_ready {
            return Err(call_signalling_gate());
        }
        self.transport.reject()?;
        self.state = Some(CallState::Ended);
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        if !self.audio_ready {
            return Err(call_signalling_gate());
        }
        self.transport.hangup()?;
        self.state = Some(CallState::Ended);
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        if !self.audio_ready {
            return Err(call_signalling_gate());
        }
        self.transport.set_muted(muted)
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

    fn take_incoming_offer(&mut self) -> Option<xbabel_core::IncomingCallOffer> {
        TeamsPersonalLibraryCall::take_incoming_offer(self)
    }
}

fn call_signalling_gate() -> ProviderError {
    personal_not_researched(PersonalOperation::CallSignalling)
}

/// Ask the Personal page for one TURN grant. SkypeToken and the TURN password stay in the page.
pub async fn request_personal_turn_grant(
    session: &session::Session,
) -> Result<PersonalTurnGrant, ProviderError> {
    let transport = PersonalCookieTransport::new(session);
    let response = transport
        .send(Request::get(calling::personal_turn::PERSONAL_TURN_URL))
        .await
        .map_err(|error| ProviderError::new(error.to_string()))?;
    calling::personal_turn::grant_from_page(&response.body).map_err(ProviderError::new)
}
