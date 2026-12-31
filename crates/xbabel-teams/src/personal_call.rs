//! Personal audio and video Call from a 1:1 Conversation.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use chatsvc::messages::MessageTransport;
use chatsvc::personal::{PersonalCookieTransport, PersonalOperation};
use session::Request;
use xbabel_core::{
    AccountId, CallCommand, CallEndKind, CallEvent, CallProgress, CallProvider, CallStartMedia,
    CallState, CallTarget, IncomingCallOffer, Participant, ProviderError,
};

pub use calling::personal_turn::PersonalTurnGrant;

use crate::personal_chat::personal_not_researched;

mod engine;
mod page_mic;
mod page_reads;
mod page_retry;

pub(crate) use engine::personal_callee;
pub use engine::{personal_call_identity, start_live_personal_call_bridge};
use page_reads::{BackgroundRead, SessionPageReads};
pub use page_reads::{
    HeldPageAnswers, PageCallControls, PersonalPageReads, held_personal_page_reads,
};

/// Sync page exchange for Personal signalling and TURN. The page holds SkypeToken and TURN passwords.
pub trait PersonalPageExchange {
    fn exchange(
        &mut self,
        method: &str,
        url: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, ProviderError>;

    /// Press the in-page accept control for a ringing Personal Call.
    fn accept_ringing(&mut self, _label: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    /// Place a **Call** on the page: open the 1:1 **Conversation** there and press its own
    /// audio or video call button. The page then builds the invitation and owns the **Call**.
    fn place_on_page(
        &mut self,
        _conversation_id: &str,
        _media: CallStartMedia,
    ) -> Result<(), ProviderError> {
        Ok(())
    }

    /// Press Hang up / Leave on the page when the Call has no conversation id.
    fn press_call_control(&mut self, _label: &str) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }
    /// Leave any open chat for the self chat «Notes» once no **Call** runs on the page, so
    /// the page reads no message for the user (ticket 05). Never waits for the page.
    fn park_off_chat(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    /// Press Dismiss on the retry screen a placed **Call** ended on, then park as above.
    fn dismiss_retry_screen(&mut self) -> Result<(), ProviderError> {
        self.park_off_chat()
    }
    /// Press the page's own mic button: «Mute mic» to mute, «Unmute mic» to unmute.
    fn press_mic(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }
}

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

    /// Conversation id from an incoming progress frame. Default ignores it.
    fn note_conversation(&mut self, _conversation_id: &str) {}

    /// Report an inbound ring. The log is the ring id only.
    fn ring(&mut self, _offer: &IncomingCallOffer) -> Result<(), ProviderError> {
        Err(call_signalling_gate())
    }

    /// Place, answer, reject, and hang up succeed on this path.
    fn live_commands_ready(&self) -> bool {
        false
    }

    /// True once, when a page call that was open is gone. Never waits for the page.
    fn observe_page_call(&mut self) -> bool {
        false
    }

    /// One unread calling-Trouter progress frame. Default is none. Never waits for the page.
    fn poll_progress(&mut self) -> Result<Option<serde_json::Value>, ProviderError> {
        Ok(None)
    }

    /// How the page call that `observe_page_call` last reported gone ended, if the page said.
    fn take_page_end_kind(&mut self) -> Option<CallEndKind> {
        None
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

/// Personal 1:1 **Call**s on the windowless Personal page: place presses the page's call
/// button, answer its Accept, hang up its Leave. Without a page exchange, place fails. Org
/// `epconv` is not used. No tokens or passwords.
/// The page reads run in the background: a take answers what the last read finished.
pub struct LivePersonalCallTransport {
    log: Rc<RefCell<Vec<String>>>,
    page: Option<Rc<RefCell<Box<dyn PersonalPageExchange>>>>,
    reads: Option<Arc<dyn PersonalPageReads>>,
    progress_read: BackgroundRead<Result<Option<serde_json::Value>, ProviderError>>,
    controls_read: BackgroundRead<Option<PageCallControls>>,
    turn_ready: bool,
    saw_page_call: bool,
    /// Accept was pressed on the page; its Hang up now means the page is in the **Call**.
    accepted: bool,
    /// The page placed a **Call**; once it showed dialing, in-call means the callee answered.
    placed_on_page: bool,
    dialed: bool,
    page_in_call: bool,
    /// Reads in a row without call controls since Accept, before the page was in the **Call**.
    gone_since_accept: u8,
    /// How the last page call ended, when its retry screen said so.
    end_kind: Option<CallEndKind>,
}

impl LivePersonalCallTransport {
    pub fn recording(log: Rc<RefCell<Vec<String>>>) -> Self {
        Self {
            log,
            page: None,
            reads: None,
            progress_read: BackgroundRead::default(),
            controls_read: BackgroundRead::default(),
            turn_ready: false,
            saw_page_call: false,
            accepted: false,
            placed_on_page: false,
            dialed: false,
            page_in_call: false,
            gone_since_accept: 0,
            end_kind: None,
        }
    }

    /// Page-backed **Call**s. Place presses the page's call button, or returns the page error.
    pub fn on_page(page: Rc<RefCell<Box<dyn PersonalPageExchange>>>) -> Self {
        Self {
            log: Rc::new(RefCell::new(Vec::new())),
            page: Some(page),
            reads: None,
            progress_read: BackgroundRead::default(),
            controls_read: BackgroundRead::default(),
            turn_ready: false,
            saw_page_call: false,
            accepted: false,
            placed_on_page: false,
            dialed: false,
            page_in_call: false,
            gone_since_accept: 0,
            end_kind: None,
        }
    }

    /// The page reads this transport runs in the background.
    pub fn with_page_reads(mut self, reads: Arc<dyn PersonalPageReads>) -> Self {
        self.reads = Some(reads);
        self
    }

    /// Live Personal page fetch. SkypeToken and the TURN password stay in the page.
    pub fn from_session(runtime: tokio::runtime::Handle, session: session::Session) -> Self {
        let reads = Arc::new(SessionPageReads {
            runtime: runtime.clone(),
            session: session.clone(),
        });
        Self::on_page(Rc::new(RefCell::new(Box::new(SessionPageExchange {
            runtime,
            session,
        }))))
        .with_page_reads(reads)
    }

    fn fetch_turn(&mut self) -> Result<(), ProviderError> {
        if self.turn_ready {
            return Ok(());
        }
        let page = self.page.as_ref().ok_or_else(call_signalling_gate)?;
        let body = page.borrow_mut().exchange(
            "GET",
            calling::personal_turn::PERSONAL_TURN_URL,
            &serde_json::json!({}),
        )?;
        calling::personal_turn::grant_from_page(&body).map_err(ProviderError::new)?;
        self.turn_ready = true;
        Ok(())
    }

    /// The **Call** on the page is over: park the page on «Notes». A park that fails leaves
    /// the page where it is and does not fail the end of the **Call**.
    fn park(&mut self) {
        if let Some(page) = self.page.as_ref() {
            let _ = page.borrow_mut().park_off_chat();
        }
    }

    /// Every Personal **Call** lives on its page, placed or rung in: the page knows the
    /// **Call**'s own `conv` id, so leaving it is pressing `label` there. Rust posts nothing.
    fn press(&mut self, label: &str) -> Result<(), ProviderError> {
        let page = self.page.as_ref().ok_or_else(call_signalling_gate)?;
        page.borrow_mut().press_call_control(label)
    }
}

impl std::fmt::Debug for LivePersonalCallTransport {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LivePersonalCallTransport")
            .field("log", &self.log)
            .finish_non_exhaustive()
    }
}

impl PersonalCallTransport for LivePersonalCallTransport {
    // No `note_conversation`: a ring's `groupChat.threadId` is the chat's `19:` id, not the
    // **Call**'s flightproxy `conv` id. A rung-in **Call** declines and hangs up on its page.
    fn ring(&mut self, offer: &IncomingCallOffer) -> Result<(), ProviderError> {
        // A rung-in **Call** is not the one this transport placed.
        self.placed_on_page = false;
        self.dialed = false;
        self.log
            .borrow_mut()
            .push(format!("ring:{}", offer.caller.id));
        Ok(())
    }

    /// The page places the **Call** on the chat's `19:` id: it builds the real invitation and
    /// plays the ringback. A `cpconv` post from Rust had no SDP and flightproxy refused it
    /// with 400 (live 2026-12-10, ticket 04).
    fn place(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.place_with_media(conversation_id, CallStartMedia::Audio)
    }

    fn place_with_media(
        &mut self,
        conversation_id: &str,
        media: CallStartMedia,
    ) -> Result<(), ProviderError> {
        let page = self.page.as_ref().ok_or_else(call_signalling_gate)?;
        page.borrow_mut().place_on_page(conversation_id, media)?;
        self.placed_on_page = true;
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        self.answer_with_media(CallStartMedia::Audio)
    }

    fn answer_with_media(&mut self, media: CallStartMedia) -> Result<(), ProviderError> {
        self.fetch_turn()?;
        // The page Accept is the answer: the page posts its own endpoint metadata on the
        // call's conv id. The id kept from the ring is the chat's `19:` id, which flightproxy
        // refuses, so a Rust-side post here stopped the answer before Accept was pressed.
        let label = match media {
            CallStartMedia::Audio => "Accept with audio",
            CallStartMedia::Video => "Accept with video",
        };
        let page = self.page.as_ref().ok_or_else(call_signalling_gate)?;
        page.borrow_mut().accept_ringing(label)?;
        self.accepted = true;
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        self.press("Decline call")
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.press("Hang up")?;
        self.park();
        Ok(())
    }

    /// The page owns the **Call**'s microphone; Rust posts no `updateEndpointState`.
    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        let page = self.page.as_ref().ok_or_else(call_signalling_gate)?;
        page.borrow_mut().press_mic(muted)
    }

    fn live_commands_ready(&self) -> bool {
        self.page.is_some()
    }

    /// An answered **Call** is connected once the page that rang it shows Hang up and no
    /// Accept. A dialed **Call** shows Hang up while it still rings out, so it does not count.
    fn remote_connected(&self) -> bool {
        self.page_in_call
    }

    fn observe_page_call(&mut self) -> bool {
        let Some(reads) = self.reads.clone() else {
            return false;
        };
        let Some(controls) = self
            .controls_read
            .take_or_begin(move || reads.call_controls())
            .flatten()
        else {
            return false;
        };
        if self.placed_on_page && controls == PageCallControls::Dialing {
            self.dialed = true;
        }
        if (self.accepted || self.dialed) && controls == PageCallControls::InCall {
            self.page_in_call = true;
        }
        // Right after Accept the page shows no call controls for a moment (live: ~2 s), then
        // Leave. That gap is not an end, unless it outlasts a few reads.
        let connecting = self.accepted && !self.page_in_call;
        if connecting && controls == PageCallControls::Gone {
            self.gone_since_accept = self.gone_since_accept.saturating_add(1);
            if self.gone_since_accept < ACCEPT_GAP_READS {
                return false;
            }
        } else {
            self.gone_since_accept = 0;
        }
        let retry = matches!(controls, PageCallControls::RetryScreen { .. });
        let open = controls != PageCallControls::Gone && !retry;
        // The retry screen ends a placed **Call** even before a read saw it dialing.
        let ended = (self.saw_page_call || (retry && self.placed_on_page)) && !open;
        if open {
            self.saw_page_call = true;
        } else if ended {
            if let PageCallControls::RetryScreen { declined } = controls
                && self.placed_on_page
                && !self.page_in_call
            {
                self.end_kind = Some(if declined {
                    CallEndKind::Declined
                } else {
                    CallEndKind::Unavailable
                });
            }
            self.saw_page_call = false;
            self.accepted = false;
            self.placed_on_page = false;
            self.dialed = false;
            self.page_in_call = false;
            self.gone_since_accept = 0;
            match self.page.as_ref() {
                Some(page) if retry => drop(page.borrow_mut().dismiss_retry_screen()),
                _ => self.park(),
            }
        }
        ended
    }

    fn poll_progress(&mut self) -> Result<Option<serde_json::Value>, ProviderError> {
        let Some(reads) = self.reads.clone() else {
            return Ok(None);
        };
        self.progress_read
            .take_or_begin(move || reads.last_progress())
            .unwrap_or(Ok(None))
    }

    fn take_page_end_kind(&mut self) -> Option<CallEndKind> {
        self.end_kind.take()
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
        self.answered.set(true);
        Ok(())
    }

    fn answer_with_media(&mut self, media: CallStartMedia) -> Result<(), ProviderError> {
        match media {
            CallStartMedia::Audio => self.answer(),
            CallStartMedia::Video => {
                self.log.borrow_mut().push("answer:video".into());
                self.answered.set(true);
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

    fn live_commands_ready(&self) -> bool {
        true
    }
}

/// Personal CallProvider. `new` stays on the CallSignalling gate.
/// `with_transport` attaches a transport; the Wave-2 gate stays until that transport's commands succeed.
#[derive(Debug, Clone)]
pub struct TeamsPersonalLibraryCall<T = UnconnectedPersonalCallTransport> {
    account_id: AccountId,
    transport: T,
    state: Option<CallState>,
    events: Vec<CallEvent>,
}

impl TeamsPersonalLibraryCall<UnconnectedPersonalCallTransport> {
    pub fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            transport: UnconnectedPersonalCallTransport,
            state: None,
            events: Vec::new(),
        }
    }
}

impl<T> TeamsPersonalLibraryCall<T> {
    /// Personal CallProvider with a transport and no active Call.
    pub fn with_transport(account_id: AccountId, transport: T) -> Self {
        Self {
            account_id,
            transport,
            state: None,
            events: Vec::new(),
        }
    }
}

impl<T: PersonalCallTransport> TeamsPersonalLibraryCall<T> {
    /// A call-control `progress` with an `8:live` caller becomes an incoming Call.
    pub fn ingest_incoming_progress(
        &mut self,
        body: &serde_json::Value,
    ) -> Result<(), ProviderError> {
        let from = body
            .get("participants")
            .and_then(|participants| participants.get("from"))
            .ok_or_else(|| ProviderError::new("incoming progress has no caller"))?;
        let id = from
            .get("id")
            .and_then(|value| value.as_str())
            .unwrap_or("")
            .to_owned();
        if !id.starts_with("8:live:") {
            return Err(ProviderError::new("incoming progress caller is not 8:live"));
        }
        let display_name = from
            .get("displayName")
            .and_then(|value| value.as_str())
            .unwrap_or("")
            .to_owned();
        let conversation_id = body
            .pointer("/groupChat/threadId")
            .and_then(|value| value.as_str())
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        if let Some(conversation_id) = conversation_id.as_deref() {
            self.transport.note_conversation(conversation_id);
        }
        self.ring_incoming(IncomingCallOffer {
            ring_id: 1,
            caller: Participant {
                id,
                display_name,
                email: None,
            },
            conversation_id,
            video: false,
            is_group: false,
            subject: None,
        });
        if self.state != Some(CallState::RingingIncoming) {
            return Err(ProviderError::new("incoming progress did not ring"));
        }
        Ok(())
    }

    /// Queue an inbound Personal Call so the Hub banner can show the caller.
    pub fn ring_incoming(&mut self, offer: xbabel_core::IncomingCallOffer) {
        if self.require_live_commands().is_err() || self.transport.ring(&offer).is_err() {
            return;
        }
        self.state = Some(CallState::RingingIncoming);
        self.events.push(CallEvent::IncomingRing(offer));
    }

    fn take_incoming_offer(&mut self) -> Option<xbabel_core::IncomingCallOffer> {
        if let Ok(Some(body)) = self.transport.poll_progress() {
            let _ = self.ingest_incoming_progress(&body);
        }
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
        self.transport.live_commands_ready()
    }

    fn page_plays_ringback(&self) -> bool {
        true
    }

    fn dispatch_call_command(&mut self, command: CallCommand) -> Result<(), ProviderError> {
        match command {
            CallCommand::Dial {
                target:
                    CallTarget::People {
                        conversation_id, ..
                    },
                media,
            } => self.place_call_with_media(&conversation_id, media),
            _ => Err(ProviderError::unsupported("dispatch_call_command")),
        }
    }

    fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.place_call_with_media(conversation_id, CallStartMedia::Audio)
    }

    fn place_call_with_media(
        &mut self,
        conversation_id: &str,
        media: CallStartMedia,
    ) -> Result<(), ProviderError> {
        self.require_live_commands()?;
        self.transport.place_with_media(conversation_id, media)?;
        self.state = Some(CallState::Dialing);
        self.events.push(CallEvent::Progress(CallProgress::Calling));
        self.events.push(CallEvent::Progress(CallProgress::Ringing));
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        self.answer_with_media(CallStartMedia::Audio)
    }

    /// Accept is pressed; the **Call** stays Dialing until the transport reports it connected.
    fn answer_with_media(&mut self, media: CallStartMedia) -> Result<(), ProviderError> {
        self.require_live_commands()?;
        self.transport.answer_with_media(media)?;
        self.state = Some(CallState::Dialing);
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        self.require_live_commands()?;
        self.transport.reject()?;
        self.state = Some(CallState::Ended);
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.require_live_commands()?;
        self.transport.hangup()?;
        self.state = Some(CallState::Ended);
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        self.require_live_commands()?;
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

    fn page_call_ended(&mut self) -> bool {
        if self.transport.observe_page_call() {
            if let Some(kind) = self.transport.take_page_end_kind() {
                self.events.push(CallEvent::EndKind(kind));
            }
            self.state = Some(CallState::Ended);
            true
        } else {
            false
        }
    }
}

struct SessionPageExchange {
    runtime: tokio::runtime::Handle,
    session: session::Session,
}

impl PersonalPageExchange for SessionPageExchange {
    fn exchange(
        &mut self,
        method: &str,
        url: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, ProviderError> {
        let session = self.session.clone();
        let method = method.to_owned();
        let url = url.to_owned();
        let body = body.clone();
        crate::org_chat::run_on_runtime(&self.runtime, move || async move {
            let transport = PersonalCookieTransport::new(&session);
            let request = if method.eq_ignore_ascii_case("GET") {
                Request::get(url)
            } else {
                Request::with_body(session::Method::Post, url, body)
            };
            let response = transport
                .send(request)
                .await
                .map_err(|error| ProviderError::new(error.to_string()))?;
            if !(200..300).contains(&response.status) {
                return Err(ProviderError::new(format!(
                    "Personal signalling answered HTTP {}",
                    response.status
                )));
            }
            Ok(response.body)
        })
    }

    fn accept_ringing(&mut self, label: &str) -> Result<(), ProviderError> {
        let session = self.session.clone();
        let label = if label == "Accept with video" {
            "Accept with video"
        } else {
            "Accept with audio"
        }
        .to_owned();
        crate::org_chat::run_on_runtime(&self.runtime, move || async move {
            let value = session
                .run_page_script(
                    session::App::Personal,
                    PERSONAL_ACCEPT_RINGING_JS,
                    &serde_json::json!({ "label": label }),
                    true,
                )
                .await
                .map_err(|error| ProviderError::new(error.to_string()))?;
            if value.get("accepted").and_then(serde_json::Value::as_bool) == Some(true) {
                Ok(())
            } else {
                Err(ProviderError::new(
                    "Personal page has no Accept control for this Call",
                ))
            }
        })
    }

    fn place_on_page(
        &mut self,
        conversation_id: &str,
        media: CallStartMedia,
    ) -> Result<(), ProviderError> {
        let session = self.session.clone();
        let args = serde_json::json!({
            "conversationId": conversation_id,
            "media": match media {
                CallStartMedia::Audio => "audio",
                CallStartMedia::Video => "video",
            },
        });
        crate::org_chat::run_on_runtime(&self.runtime, move || async move {
            let value = session
                .run_page_script(session::App::Personal, PERSONAL_PLACE_CALL_JS, &args, true)
                .await
                .map_err(|error| ProviderError::new(error.to_string()))?;
            if value.get("placed").and_then(serde_json::Value::as_bool) == Some(true) {
                return Ok(());
            }
            // Only the reasons the script names; page text is never echoed.
            let reason = value.get("reason").and_then(serde_json::Value::as_str);
            Err(ProviderError::new(if reason == Some("not-listed") {
                "Personal page does not list this Conversation, so it cannot call it"
            } else {
                "Personal page shows no call button for this Conversation"
            }))
        })
    }

    /// Runs the park on the runtime and returns at once: the **Hub** tick never waits for it.
    fn park_off_chat(&mut self) -> Result<(), ProviderError> {
        let session = self.session.clone();
        self.runtime.spawn(async move {
            let _ = park_personal_page(&session).await;
        });
        Ok(())
    }

    /// Dismiss, then park, in that order on the runtime. The **Hub** tick never waits for it.
    fn dismiss_retry_screen(&mut self) -> Result<(), ProviderError> {
        let session = self.session.clone();
        self.runtime.spawn(async move {
            let _ = page_retry::dismiss_retry_screen(&session).await;
            let _ = park_personal_page(&session).await;
        });
        Ok(())
    }

    fn press_mic(&mut self, muted: bool) -> Result<(), ProviderError> {
        let session = self.session.clone();
        crate::org_chat::run_on_runtime(&self.runtime, move || async move {
            page_mic::press_page_mic(&session, muted).await
        })
    }

    fn press_call_control(&mut self, label: &str) -> Result<(), ProviderError> {
        let session = self.session.clone();
        let label = label.to_owned();
        crate::org_chat::run_on_runtime(&self.runtime, move || async move {
            let value = session
                .run_page_script(
                    session::App::Personal,
                    PERSONAL_PRESS_CALL_CONTROL_JS,
                    &serde_json::json!({ "label": label }),
                    true,
                )
                .await
                .map_err(|error| ProviderError::new(error.to_string()))?;
            if value.get("pressed").and_then(serde_json::Value::as_bool) == Some(true) {
                Ok(())
            } else {
                Err(ProviderError::new(format!(
                    "Personal page has no {label} control for this Call"
                )))
            }
        })
    }
}

/// Call-controls reads without controls after Accept that still count as connecting.
const ACCEPT_GAP_READS: u8 = 8;

fn call_signalling_gate() -> ProviderError {
    personal_not_researched(PersonalOperation::CallSignalling)
}

impl<T: PersonalCallTransport> TeamsPersonalLibraryCall<T> {
    fn require_live_commands(&self) -> Result<(), ProviderError> {
        if self.transport.live_commands_ready() {
            Ok(())
        } else {
            Err(call_signalling_gate())
        }
    }
}

const PERSONAL_ACCEPT_RINGING_JS: &str = r#"
const label = args.label === "Accept with video" ? "Accept with video" : "Accept with audio";
const button = document.querySelector('button[aria-label="' + label + '"]');
if (!button) {
  return { accepted: false };
}
button.click();
return { accepted: true };
"#;

/// Opens the 1:1 **Conversation** on the page (its list treeitem ends with `|<19: id>`) unless
/// its `chat-header-<id>` already shows, then presses the page's own call button. Polls for the
/// button at most ~5 s (live probe 2026-12-10: dialing shows about 1 s after the press).
const PERSONAL_PLACE_CALL_JS: &str = r#"
const id = String(args.conversationId || "");
const tid = args.media === "video" ? "chat-call-video-button" : "chat-call-audio-button";
const pause = function (ms) {
  return new Promise(function (resolve) { setTimeout(resolve, ms); });
};
const headerShown = function () {
  return !!id && !!document.getElementById("chat-header-" + id);
};
if (!headerShown()) {
  let item = null;
  const items = document.querySelectorAll("[data-fui-tree-item-value]");
  for (let i = 0; i < items.length && !item; i++) {
    const value = items[i].getAttribute("data-fui-tree-item-value") || "";
    if (id && value.endsWith("|" + id)) {
      item = items[i];
    }
  }
  if (!item) {
    return { placed: false, reason: "not-listed" };
  }
  item.click();
}
let button = null;
for (let tries = 0; tries < 20 && !button; tries++) {
  if (headerShown()) {
    button = document.querySelector('button[data-tid="' + tid + '"]');
  }
  if (!button) {
    await pause(250);
  }
}
if (!button) {
  return { placed: false, reason: "no-button" };
}
button.click();
return { placed: true };
"#;

const PERSONAL_PRESS_CALL_CONTROL_JS: &str = r#"
const wanted = args.label === "Hang up" ? "Hang up" : args.label;
const labels = [wanted, "Hang up", "Leave", "Leave call"];
let button = null;
for (const label of labels) {
  button = document.querySelector('button[aria-label="' + label + '"]');
  if (button) {
    break;
  }
}
if (!button) {
  return { pressed: false };
}
button.click();
return { pressed: true };
"#;

const PERSONAL_CALLING_PROGRESS_JS: &str = r#"
const slot = window.__xbabelPersonalCallingTrouter;
if (!slot || typeof slot.last !== "string" || !slot.last) {
  return null;
}
const raw = slot.last;
slot.last = "";
try {
  return JSON.parse(raw);
} catch (error) {
  return null;
}
"#;

const PERSONAL_CALLING_TROUTER_JS: &str = r#"
const host = "go.trouter.teams.microsoft.com";
const ringable = true;
const url = "wss://go.trouter.teams.microsoft.com/v4/c";
if (!window.__xbabelPersonalCallingTrouter) {
  window.__xbabelPersonalCallingTrouter = { host: host, ringable: ringable };
  const rememberCaller = function (text) {
    if (typeof text !== "string" || !text) {
      return;
    }
    let parsed;
    try {
      parsed = JSON.parse(text);
    } catch (error) {
      return;
    }
    const caller = findCaller(parsed, 0);
    if (!caller) {
      return;
    }
    const kept = {
      participants: { from: { id: caller.id, displayName: caller.displayName } },
    };
    const threadId = findThread(parsed, 0);
    if (threadId) {
      kept.groupChat = { threadId: threadId };
    }
    window.__xbabelPersonalCallingTrouter.last = JSON.stringify(kept);
  };
  const skipSecret = function (key) {
    return /sdp|blob|token|password|secret|authorization|cookie|mediaContent/i.test(key);
  };
  const findCaller = function (value, depth) {
    if (!value || typeof value !== "object" || depth > 5) {
      return null;
    }
    const from = value.participants && value.participants.from;
    if (from && typeof from.id === "string" && from.id.indexOf("8:live:") === 0) {
      return {
        id: from.id,
        displayName: typeof from.displayName === "string" ? from.displayName : "",
      };
    }
    const children = Array.isArray(value)
      ? value.slice(0, 8)
      : Object.keys(value)
          .filter(function (key) { return !skipSecret(key); })
          .map(function (key) { return value[key]; });
    for (let i = 0; i < children.length; i++) {
      const found = findCaller(children[i], depth + 1);
      if (found) {
        return found;
      }
    }
    return null;
  };
  const findThread = function (value, depth) {
    if (!value || typeof value !== "object" || depth > 5) {
      return null;
    }
    const thread = value.groupChat && value.groupChat.threadId;
    if (typeof thread === "string" && thread.indexOf("19:") === 0) {
      return thread;
    }
    if (typeof value.threadId === "string" && value.threadId.indexOf("19:") === 0) {
      return value.threadId;
    }
    if (typeof value.conversationId === "string" && value.conversationId.indexOf("19:") === 0) {
      return value.conversationId;
    }
    const children = Array.isArray(value)
      ? value.slice(0, 8)
      : Object.keys(value)
          .filter(function (key) { return !skipSecret(key); })
          .map(function (key) { return value[key]; });
    for (let i = 0; i < children.length; i++) {
      const found = findThread(children[i], depth + 1);
      if (found) {
        return found;
      }
    }
    return null;
  };
  const originalFetch = window.fetch;
  window.fetch = function (input, init) {
    const requestUrl = typeof input === "string" ? input : (input && input.url) || "";
    return originalFetch.apply(this, arguments).then(function (response) {
      if (String(requestUrl).indexOf("cc/v1/forked") !== -1 && String(requestUrl).indexOf("/attach") !== -1) {
        response.clone().text().then(rememberCaller).catch(function () {});
      }
      return response;
    });
  };
  const socket = new WebSocket(url);
  socket.onmessage = function (event) {
    rememberCaller(String(event.data || ""));
  };
}
return { host: host, ringable: ringable, started: true };
"#;

/// Start the ringable Personal calling Trouter inside the page. Chat realtime stays off.
pub async fn start_personal_calling_trouter(
    session: &session::Session,
) -> Result<(), ProviderError> {
    session
        .run_page_script(
            session::App::Personal,
            PERSONAL_CALLING_TROUTER_JS,
            &serde_json::json!({}),
            true,
        )
        .await
        .map(|_| ())
        .map_err(|error| ProviderError::new(error.to_string()))
}

/// Parks the windowless Personal page on the self chat «Notes» (`48:notes`) when another chat's
/// `chat-header-<id>` shows. The headless page counts as visible and focused, so Teams web marks
/// each new message of an open chat read for the user (ticket 05). No chat open or «Notes» already
/// open: nothing to do. No waits: one look and at most one click.
const PERSONAL_PARK_PAGE_JS: &str = r#"
const notes = "48:notes";
const header = document.querySelector('[id^="chat-header-"]');
if (!header) {
  return { parked: true, open: "none" };
}
if (header.id === "chat-header-" + notes) {
  return { parked: true, open: "notes" };
}
let item = null;
const items = document.querySelectorAll("[data-fui-tree-item-value]");
for (let i = 0; i < items.length && !item; i++) {
  const value = items[i].getAttribute("data-fui-tree-item-value") || "";
  if (value.endsWith("|" + notes)) {
    item = items[i];
  }
}
if (!item) {
  return { parked: false, reason: "not-listed" };
}
item.click();
return { parked: true, open: "other" };
"#;

/// Park the Personal page off any real **Conversation**, on «Notes». If the page does not list
/// «Notes», it stays where it is and this reports so; page text is never echoed.
pub async fn park_personal_page(session: &session::Session) -> Result<(), ProviderError> {
    park_once(session).await.map(|_| ())
}

/// One park check. `Ok(true)` once the page shows «Notes».
async fn park_once(session: &session::Session) -> Result<bool, ProviderError> {
    let value = session
        .run_page_script(
            session::App::Personal,
            PERSONAL_PARK_PAGE_JS,
            &serde_json::json!({}),
            true,
        )
        .await
        .map_err(|error| ProviderError::new(error.to_string()))?;
    if value.get("parked").and_then(serde_json::Value::as_bool) == Some(true) {
        Ok(value.get("open").and_then(serde_json::Value::as_str) == Some("notes"))
    } else {
        Err(ProviderError::new(
            "Personal page does not list «Notes», so it stays on its chat",
        ))
    }
}

/// Park the Personal page until it stays off a real chat: Teams reopens the last chat some
/// seconds after the page loads, after a one-shot park already ran (live 2026-12-10). Checks
/// `checks` times, `every` apart, on the runtime; each check parks if another chat shows.
/// Stops once the page shows «Notes». Reports the last check's error, if any.
pub async fn settle_personal_page_park(
    session: &session::Session,
    checks: u32,
    every: std::time::Duration,
) -> Result<(), ProviderError> {
    let mut last = Ok(());
    for check in 0..checks {
        if check > 0 {
            tokio::time::sleep(every).await;
        }
        match park_once(session).await {
            Ok(true) => return Ok(()),
            Ok(false) => last = Ok(()),
            Err(error) => last = Err(error),
        }
    }
    last
}

/// The attach-time park: Teams reopens the last chat on load and would read it for the user.
/// Up to ~30 s, a check every 2 s, until the page shows «Notes».
pub async fn settle_personal_page_park_on_attach(
    session: &session::Session,
) -> Result<(), ProviderError> {
    settle_personal_page_park(session, 15, std::time::Duration::from_secs(2)).await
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
