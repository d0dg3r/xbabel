//! «Auflegen» and «Ablehnen» end the **Call** in the **Hub** whatever the **Provider** answers
//! (call-end-and-signaling 02, audit A10).

use super::*;
use xbabel_core::{IncomingCallOffer, Participant};
use xbabel_store::SqliteHubStore;

/// A connected **Call** whose hangup and reject fail.
struct RefusingCall {
    account_id: AccountId,
}

impl CallProvider for RefusingCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn call_state(&self) -> Option<CallState> {
        Some(CallState::Connected)
    }
    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::new("reject did not reach Teams"))
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::new("hangup did not reach Teams"))
    }
    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
}

fn work() -> AccountId {
    AccountId("work".into())
}

fn hub() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot(HubConfig::default(), Box::new(store)).expect("boot")
}

fn connected(hub: &mut HubController) {
    hub.call.active_call_conversation_id = Some("19:ada".into());
    hub.apply_reported_call(work(), Some(CallState::Connected));
    assert!(
        hub.call_banner().is_some(),
        "the Call is live before the hangup"
    );
}

#[test]
fn a_failed_hangup_returns_the_error_and_still_ends_the_call() {
    let mut hub = hub();
    hub.attach_call_provider(Box::new(RefusingCall { account_id: work() }));
    connected(&mut hub);

    let err = hub.hangup_call(&work()).expect_err("the Provider refused");

    assert_eq!(err.to_string(), "hangup did not reach Teams");
    assert_eq!(hub.call_banner(), None);
    assert_eq!(hub.active_call_account(), None);
}

#[test]
fn a_hangup_without_a_call_provider_still_ends_the_call() {
    let mut hub = hub();
    connected(&mut hub);

    assert!(hub.hangup_call(&work()).is_err());

    assert_eq!(hub.call_banner(), None);
    assert_eq!(hub.active_call_account(), None);
}

#[test]
fn a_failed_reject_returns_the_error_and_the_ring_is_gone() {
    let mut hub = hub();
    hub.attach_call_provider(Box::new(RefusingCall { account_id: work() }));
    hub.incoming_offer = Some((
        work(),
        IncomingCallOffer {
            ring_id: 7,
            caller: Participant {
                id: "8:orgid:grace".into(),
                display_name: "Grace".into(),
                email: None,
            },
            conversation_id: Some("19:grace".into()),
            video: false,
            is_group: false,
            subject: None,
        },
    ));
    hub.set_call_banner(Some(CallBanner {
        account_id: work(),
        state: CallState::RingingIncoming,
    }));

    let err = hub.reject_call(&work()).expect_err("the Provider refused");

    assert_eq!(err.to_string(), "reject did not reach Teams");
    assert_eq!(hub.call_banner(), None);
    assert!(hub.incoming_offer.is_none());
}

/// A connected **Call** that logs its hangups.
struct LoggingCall {
    account_id: AccountId,
    hangups: std::rc::Rc<std::cell::Cell<usize>>,
}

impl CallProvider for LoggingCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn call_state(&self) -> Option<CallState> {
        Some(CallState::Connected)
    }
    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.hangups.set(self.hangups.get() + 1);
        Ok(())
    }
    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
}

#[test]
fn a_quit_without_a_call_is_due_at_once() {
    let mut hub = hub();
    assert!(hub.request_quit());
}

#[test]
fn a_quit_during_a_call_hangs_up_and_is_due_only_after_the_hangup_ticks() {
    let mut hub = hub();
    let hangups = std::rc::Rc::new(std::cell::Cell::new(0));
    hub.attach_call_provider(Box::new(LoggingCall {
        account_id: work(),
        hangups: std::rc::Rc::clone(&hangups),
    }));
    connected(&mut hub);

    assert!(!hub.request_quit());

    assert_eq!(hangups.get(), 1);
    let mut ticks = 1;
    while !hub.take_due_quit() {
        ticks += 1;
        assert!(ticks < 100, "the quit never became due");
    }
    assert!(ticks > 1, "the hangup got no ticks");
}

#[test]
fn the_shell_tick_shows_a_failed_hangup_once() {
    let mut hub = hub();
    hub.set_interface_language(InterfaceLanguage::German)
        .expect("language");
    hub.attach_call_provider(Box::new(RefusingCall { account_id: work() }));
    connected(&mut hub);
    let _ = hub.hangup_call(&work());

    let shown = crate::ui_stage::poll_meeting_notice(&mut hub, None, 0);

    assert_eq!(
        shown.as_deref(),
        Some("Auflegen hat den Call nur hier beendet: hangup did not reach Teams")
    );
    assert_eq!(
        crate::ui_stage::poll_meeting_notice(&mut hub, None, 0),
        None
    );
}
