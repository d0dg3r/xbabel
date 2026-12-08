//! A Jitsi meeting that cannot run natively falls back to the **MeetingStage** with a notice
//! (ticket jitsi-native-call 03).

use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use xbabel_core::{CallEvent, MeetingRefusal};
use xbabel_store::InMemorySecretStore;

const JITSI_URL: &str = "https://meet.jit.si/xbabel-standup";

/// The Jitsi `CallProvider` stand-in: the test queues the events it reports.
struct FakeJitsiCall {
    account_id: AccountId,
    state: Option<CallState>,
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
    fn join_meeting(&mut self, _meeting_url: &str) -> Result<(), ProviderError> {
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

/// The **Hub**, the provider's event queue, and the URLs the `FakeStage` opened.
type FallbackHub = (
    HubController,
    Rc<RefCell<Vec<CallEvent>>>,
    Rc<RefCell<Vec<(AccountId, ContextKind, String)>>>,
);

fn boot_hub(stage: Box<dyn xbabel_stage::MeetingStageController>) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot_with_stage(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
        stage,
    )
    .expect("boot")
}

/// Hub with the Jitsi **Call** joined from a **UnifiedEvent**, still dialing.
fn joined_with_stage(
    stage: Box<dyn xbabel_stage::MeetingStageController>,
) -> (HubController, Rc<RefCell<Vec<CallEvent>>>) {
    let mut hub = boot_hub(stage);
    let queued = Rc::new(RefCell::new(Vec::new()));
    hub.attach_call_provider(Box::new(FakeJitsiCall {
        account_id: jitsi_hub_account_id(),
        state: None,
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
    (hub, queued)
}

fn joined() -> FallbackHub {
    let opened = Rc::new(RefCell::new(Vec::new()));
    let (hub, queued) = joined_with_stage(Box::new(FakeStage {
        opened: Rc::clone(&opened),
        muted: Rc::new(RefCell::new(false)),
        closed: Rc::new(RefCell::new(0)),
    }));
    (hub, queued, opened)
}

/// The Provider reports `refusal` and ends the **Call**, as `xbabel-jitsi` does.
fn refuse(queued: &Rc<RefCell<Vec<CallEvent>>>, refusal: MeetingRefusal) {
    queued.borrow_mut().extend([
        CallEvent::Refused(refusal),
        CallEvent::State(CallState::Ended),
    ]);
}

#[test]
fn each_fallback_refusal_ends_the_native_call_and_opens_the_meeting_stage_for_the_same_url() {
    for refusal in [
        MeetingRefusal::Lobby,
        MeetingRefusal::E2ee,
        MeetingRefusal::ClientRefused(vec!["SSRC_REWRITING_V1".into()]),
        MeetingRefusal::SignInRequired,
        MeetingRefusal::Unsupported,
        MeetingRefusal::Unavailable,
        MeetingRefusal::PasswordRequired,
        MeetingRefusal::WaitingForHost,
    ] {
        let (mut hub, queued, opened) = joined();
        refuse(&queued, refusal.clone());

        hub.poll_jitsi_call_events();

        let urls: Vec<String> = opened
            .borrow()
            .iter()
            .map(|(_, _, url)| url.clone())
            .collect();
        assert_eq!(urls, vec![JITSI_URL.to_string()], "{refusal:?}");
        assert!(
            hub.active_call_account().is_none(),
            "{refusal:?} leaves no live Call"
        );
        assert!(
            hub.active_stage().is_some(),
            "{refusal:?} shows the MeetingStage"
        );
    }
}

#[test]
fn the_fallback_notice_names_the_lobby_in_one_german_line() {
    let (mut hub, queued, _opened) = joined();
    hub.resolve_interface_language("de");
    refuse(&queued, MeetingRefusal::Lobby);

    hub.poll_jitsi_call_events();

    assert_eq!(
        hub.take_meeting_notice().as_deref(),
        Some("Lobby: Meeting in der MeetingStage geöffnet.")
    );
}

#[test]
fn the_fallback_notice_names_each_reason_in_english() {
    let cases = [
        (
            MeetingRefusal::E2ee,
            "End-to-end encrypted: meeting opened in the MeetingStage.",
        ),
        (
            MeetingRefusal::ClientRefused(vec!["SSRC_REWRITING_V1".into()]),
            "Server refuses this client (SSRC_REWRITING_V1): meeting opened in the MeetingStage.",
        ),
        (
            MeetingRefusal::SignInRequired,
            "Sign-in required: meeting opened in the MeetingStage.",
        ),
        (
            MeetingRefusal::Unsupported,
            "Visitor redirect: meeting opened in the MeetingStage.",
        ),
        (
            MeetingRefusal::Unavailable,
            "Native join unavailable: meeting opened in the MeetingStage.",
        ),
        (
            MeetingRefusal::PasswordRequired,
            "Password required: meeting opened in the MeetingStage.",
        ),
        (
            MeetingRefusal::WaitingForHost,
            "Waiting for the host: meeting opened in the MeetingStage.",
        ),
    ];
    for (refusal, expected) in cases {
        let (mut hub, queued, _opened) = joined();
        hub.resolve_interface_language("en");
        refuse(&queued, refusal);

        hub.poll_jitsi_call_events();

        assert_eq!(hub.take_meeting_notice().as_deref(), Some(expected));
    }
}

#[test]
fn an_e2ee_presence_after_the_call_connected_also_falls_back_to_the_meeting_stage() {
    let (mut hub, queued, opened) = joined();
    queued
        .borrow_mut()
        .push(CallEvent::State(CallState::Connected));
    hub.poll_jitsi_call_events();
    assert!(hub.active_call_account().is_some(), "connected first");
    refuse(&queued, MeetingRefusal::E2ee);

    hub.poll_jitsi_call_events();

    assert!(hub.active_call_account().is_none());
    assert!(!hub.active_call_media());
    assert_eq!(opened.borrow().len(), 1);
    assert!(hub.active_stage().is_some());
}

#[test]
fn a_meeting_stage_that_fails_to_open_shows_the_error_and_stays_inactive() {
    let (mut hub, queued) = joined_with_stage(Box::new(ErrStage));
    refuse(&queued, MeetingRefusal::Lobby);

    hub.poll_jitsi_call_events();

    let notice = hub.take_meeting_notice().unwrap_or_default();
    assert!(notice.contains("Stage spawn failed"), "{notice}");
    assert!(hub.active_stage().is_none());
    assert!(hub.active_call_account().is_none());
}

#[test]
fn the_shell_shows_the_notice_the_hub_returned_after_a_fallback() {
    let (mut hub, queued, _opened) = joined();
    hub.resolve_interface_language("en");
    refuse(&queued, MeetingRefusal::Lobby);

    let shown = crate::ui_stage::poll_meeting_notice(&mut hub, Some("older line".into()));

    assert_eq!(
        shown.as_deref(),
        Some("Lobby: meeting opened in the MeetingStage.")
    );
}
