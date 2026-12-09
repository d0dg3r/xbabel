//! A locked room asks for its password and a room without its host waits; neither opens the
//! **MeetingStage** (ticket jitsi-native-call 04).

use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use xbabel_core::{CallEvent, MeetingRefusal};
use xbabel_store::InMemorySecretStore;

const JITSI_URL: &str = "https://meet.jit.si/xbabel-standup";

/// The Jitsi `CallProvider` stand-in: logs each join, reports the events the test queues.
struct FakeJitsiCall {
    account_id: AccountId,
    state: Option<CallState>,
    joins: Rc<RefCell<Vec<String>>>,
    queued: Rc<RefCell<Vec<CallEvent>>>,
}

impl CallProvider for FakeJitsiCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn call_state(&self) -> Option<CallState> {
        self.state
    }
    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("place_call"))
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("answer"))
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("reject"))
    }
    fn join_meeting(&mut self, meeting_url: &str) -> Result<(), ProviderError> {
        self.joins.borrow_mut().push(meeting_url.to_string());
        self.state = Some(CallState::Dialing);
        Ok(())
    }
    fn join_meeting_with_password(
        &mut self,
        meeting_url: &str,
        password: &str,
    ) -> Result<(), ProviderError> {
        self.joins
            .borrow_mut()
            .push(format!("{meeting_url} password={password}"));
        self.state = Some(CallState::Dialing);
        Ok(())
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Ended);
        Ok(())
    }
    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
    fn drain_call_events(&mut self) -> Vec<CallEvent> {
        let events = std::mem::take(&mut *self.queued.borrow_mut());
        for event in &events {
            if let CallEvent::State(state) = event {
                self.state = Some(*state);
            }
        }
        events
    }
}

/// The joined **Hub** and what the test watches: the provider's joins and queue, and the
/// URLs the `FakeStage` opened.
struct Joined {
    hub: HubController,
    joins: Rc<RefCell<Vec<String>>>,
    queued: Rc<RefCell<Vec<CallEvent>>>,
    opened: Rc<RefCell<Vec<(AccountId, ContextKind, String)>>>,
}

impl Joined {
    /// The Provider reports `refusal` and ends the **Call**, as `xbabel-jitsi` does.
    fn refuse(&mut self, refusal: MeetingRefusal) {
        self.queued.borrow_mut().extend([
            CallEvent::Refused(refusal),
            CallEvent::State(CallState::Ended),
        ]);
        self.hub.poll_jitsi_call_events();
    }
}

/// Hub with the Jitsi **Call** joined from a **UnifiedEvent**, still dialing.
fn joined() -> Joined {
    let opened = Rc::new(RefCell::new(Vec::new()));
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_stage(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        Box::new(FakeStage {
            opened: Rc::clone(&opened),
            muted: Rc::new(RefCell::new(false)),
            closed: Rc::new(RefCell::new(0)),
        }),
    )
    .expect("boot");
    let joins = Rc::new(RefCell::new(Vec::new()));
    let queued = Rc::new(RefCell::new(Vec::new()));
    hub.attach_call_provider(Box::new(FakeJitsiCall {
        account_id: jitsi_hub_account_id(),
        state: None,
        joins: Rc::clone(&joins),
        queued: Rc::clone(&queued),
    }));
    hub.cached_events.push(UnifiedEvent {
        id: "standup".into(),
        title: "Standup".into(),
        start_epoch_secs: 10,
        end_epoch_secs: 20,
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: JITSI_URL.into(),
        }],
        ..UnifiedEvent::default()
    });
    hub.join_event_meeting("standup", 11).expect("Jitsi Call");
    Joined {
        hub,
        joins,
        queued,
        opened,
    }
}

#[test]
fn password_required_asks_for_the_password_instead_of_opening_the_meeting_stage() {
    let mut j = joined();

    j.refuse(MeetingRefusal::PasswordRequired);

    assert_eq!(
        j.hub.jitsi_join_wait(),
        Some(JitsiJoinWait::Password { wrong: false })
    );
    assert!(j.opened.borrow().is_empty());
    assert!(j.hub.active_stage().is_none());
}

#[test]
fn submitting_the_password_retries_the_native_join_with_it() {
    let mut j = joined();
    j.refuse(MeetingRefusal::PasswordRequired);

    j.hub.submit_jitsi_password("s3cret").expect("retry");

    assert_eq!(
        j.joins.borrow().last().map(String::as_str),
        Some("https://meet.jit.si/xbabel-standup password=s3cret")
    );
    assert_eq!(j.hub.active_call_account(), Some(&jitsi_hub_account_id()));
    assert_eq!(j.hub.jitsi_join_wait(), None);
}

#[test]
fn a_wrong_password_prompts_again_and_does_not_fall_back() {
    let mut j = joined();
    j.refuse(MeetingRefusal::PasswordRequired);
    j.hub.submit_jitsi_password("typo").expect("retry");

    j.refuse(MeetingRefusal::PasswordRequired);

    assert_eq!(
        j.hub.jitsi_join_wait(),
        Some(JitsiJoinWait::Password { wrong: true })
    );
    assert!(j.opened.borrow().is_empty());
    assert!(j.hub.active_call_account().is_none());
}

#[test]
fn cancelling_the_password_prompt_leaves_no_call_and_no_meeting_stage() {
    let mut j = joined();
    j.refuse(MeetingRefusal::PasswordRequired);

    j.hub.cancel_jitsi_join();

    assert_eq!(j.hub.jitsi_join_wait(), None);
    assert!(j.hub.active_call_account().is_none());
    assert!(j.hub.active_stage().is_none());
    assert!(j.opened.borrow().is_empty());
}

#[test]
fn waiting_for_host_shows_the_waiting_state_and_keeps_the_meeting_stage_inactive() {
    let mut j = joined();

    j.refuse(MeetingRefusal::WaitingForHost);

    assert_eq!(j.hub.jitsi_join_wait(), Some(JitsiJoinWait::Host));
    assert!(j.opened.borrow().is_empty());
    assert!(j.hub.active_stage().is_none());
}

#[test]
fn waiting_for_host_retries_the_native_join_every_five_seconds() {
    let mut j = joined();
    j.refuse(MeetingRefusal::WaitingForHost);
    let joins_before = j.joins.borrow().len();

    j.hub.retry_jitsi_waiting(100);
    j.hub.retry_jitsi_waiting(104);
    assert_eq!(
        j.joins.borrow().len(),
        joins_before,
        "not before five seconds"
    );

    j.hub.retry_jitsi_waiting(105);

    assert_eq!(j.joins.borrow().len(), joins_before + 1);
    assert_eq!(j.joins.borrow().last().map(String::as_str), Some(JITSI_URL));
    assert_eq!(j.hub.jitsi_join_wait(), Some(JitsiJoinWait::Host));
}

#[test]
fn the_waiting_state_ends_when_the_retried_join_connects() {
    let mut j = joined();
    j.refuse(MeetingRefusal::WaitingForHost);
    j.hub.retry_jitsi_waiting(100);
    j.hub.retry_jitsi_waiting(105);

    j.queued
        .borrow_mut()
        .push(CallEvent::State(CallState::Connected));
    j.hub.poll_jitsi_call_events();

    assert_eq!(j.hub.jitsi_join_wait(), None);
    assert_eq!(j.hub.active_call_account(), Some(&jitsi_hub_account_id()));
    assert!(j.hub.active_stage().is_none());
}

#[test]
fn cancelling_the_wait_for_the_host_hangs_up_the_retry_and_stops_retrying() {
    let mut j = joined();
    j.refuse(MeetingRefusal::WaitingForHost);
    j.hub.retry_jitsi_waiting(100);
    j.hub.retry_jitsi_waiting(105);
    let joins = j.joins.borrow().len();

    j.hub.cancel_jitsi_join();
    j.hub.retry_jitsi_waiting(200);
    j.hub.retry_jitsi_waiting(300);

    assert_eq!(j.joins.borrow().len(), joins);
    assert_eq!(j.hub.jitsi_join_wait(), None);
    assert!(j.hub.active_call_account().is_none());
    assert!(j.hub.active_stage().is_none());
}

#[test]
fn joining_the_meeting_again_from_the_event_replaces_the_password_prompt() {
    let mut j = joined();
    j.refuse(MeetingRefusal::PasswordRequired);

    j.hub.join_event_meeting("standup", 30).expect("join again");

    assert_eq!(j.hub.jitsi_join_wait(), None);
    assert_eq!(j.hub.active_call_account(), Some(&jitsi_hub_account_id()));
}

#[test]
fn the_waiting_prompt_says_warten_auf_gastgeber_without_a_password_field() {
    let mut j = joined();
    j.hub.resolve_interface_language("de");
    j.refuse(MeetingRefusal::WaitingForHost);

    let prompt = j.hub.jitsi_join_prompt().expect("prompt");

    assert_eq!(prompt.title, "Warten auf Gastgeber");
    assert!(!prompt.password_field);
    assert_eq!(prompt.cancel_label, "Abbrechen");
}

#[test]
fn the_password_prompt_has_a_field_and_says_when_the_password_was_wrong() {
    let mut j = joined();
    j.hub.resolve_interface_language("en");
    j.refuse(MeetingRefusal::PasswordRequired);
    assert_eq!(j.hub.jitsi_join_prompt().expect("prompt").hint, None);
    j.hub.submit_jitsi_password("typo").expect("retry");

    j.refuse(MeetingRefusal::PasswordRequired);

    let prompt = j.hub.jitsi_join_prompt().expect("prompt");
    assert_eq!(prompt.title, "This meeting needs a password");
    assert!(prompt.password_field);
    assert_eq!(prompt.submit_label, Some("Join"));
    assert_eq!(prompt.hint, Some("Wrong password. Try again."));
}

#[test]
fn a_waiting_join_from_today_switches_to_calls_where_the_cockpit_shows_it() {
    let mut j = joined();
    j.hub.set_section(HubSection::Today);

    j.refuse(MeetingRefusal::PasswordRequired);

    assert_eq!(j.hub.section(), HubSection::Calls);
}

#[test]
fn the_shell_submits_the_typed_password_and_cancels_through_the_hub() {
    use crate::ui_call_cockpit::jitsi_wait::{JitsiWaitAction, dispatch_jitsi_wait_action};
    let mut j = joined();
    j.refuse(MeetingRefusal::PasswordRequired);

    let error = dispatch_jitsi_wait_action(&mut j.hub, JitsiWaitAction::Submit, "s3cret");

    assert_eq!(error, None);
    assert_eq!(
        j.joins.borrow().last().map(String::as_str),
        Some("https://meet.jit.si/xbabel-standup password=s3cret")
    );
    j.refuse(MeetingRefusal::PasswordRequired);
    dispatch_jitsi_wait_action(&mut j.hub, JitsiWaitAction::Cancel, "");
    assert_eq!(j.hub.jitsi_join_wait(), None);
}

#[test]
fn the_shell_tick_retries_the_join_while_waiting_for_the_host() {
    let mut j = joined();
    j.refuse(MeetingRefusal::WaitingForHost);
    let joins = j.joins.borrow().len();

    crate::ui_stage::poll_meeting_notice(&mut j.hub, None, 100);
    crate::ui_stage::poll_meeting_notice(&mut j.hub, None, 105);

    assert_eq!(j.joins.borrow().len(), joins + 1);
}

#[test]
fn a_password_with_no_meeting_waiting_for_it_is_refused_and_joins_nothing() {
    let mut j = joined();
    j.refuse(MeetingRefusal::PasswordRequired);
    j.hub.cancel_jitsi_join();

    let submitted = j.hub.submit_jitsi_password("s3cret");

    assert!(submitted.is_err());
    assert_eq!(j.joins.borrow().clone(), vec![JITSI_URL.to_string()]);
}
