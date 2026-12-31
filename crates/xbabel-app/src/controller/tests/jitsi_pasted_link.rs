//! A meeting link pasted in Calls joins Jitsi natively, routes a Teams Org link as Smart-Join
//! does, and opens the **MeetingStage** for the rest (ticket jitsi-native-call 05).

use super::*;
use std::cell::RefCell;
use std::rc::Rc;
use xbabel_core::{CallEvent, MeetingRefusal};
use xbabel_store::InMemorySecretStore;

const SELF_HOSTED_URL: &str = "https://meet.example.org/xbabel-standup";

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

/// The **Hub** with the Jitsi provider attached, and what the test watches.
pub(super) struct Pasting {
    pub(super) hub: HubController,
    pub(super) joins: Rc<RefCell<Vec<String>>>,
    queued: Rc<RefCell<Vec<CallEvent>>>,
    pub(super) opened: Rc<RefCell<Vec<(AccountId, ContextKind, String)>>>,
}

pub(super) fn pasting_with(config: HubConfig) -> Pasting {
    let opened = Rc::new(RefCell::new(Vec::new()));
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_stage(
        config,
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
    Pasting {
        hub,
        joins,
        queued,
        opened,
    }
}

fn pasting() -> Pasting {
    pasting_with(HubConfig::default())
}

#[test]
fn a_pasted_self_hosted_link_joins_natively_on_the_jitsi_provider() {
    let mut p = pasting();

    p.hub
        .join_meeting_link(SELF_HOSTED_URL, 11)
        .expect("native join");

    assert_eq!(p.joins.borrow().as_slice(), [SELF_HOSTED_URL.to_string()]);
    assert!(p.opened.borrow().is_empty(), "no MeetingStage yet");
    assert_eq!(
        p.hub.active_call_account().map(|id| id.0.clone()),
        Some(jitsi_hub_account_id().0)
    );
}

#[test]
fn a_pasted_link_the_provider_reports_as_not_jitsi_opens_the_meeting_stage_for_it() {
    let mut p = pasting();
    p.hub
        .join_meeting_link(SELF_HOSTED_URL, 11)
        .expect("native join");
    p.queued.borrow_mut().extend([
        CallEvent::Refused(MeetingRefusal::Unavailable),
        CallEvent::State(CallState::Ended),
    ]);

    p.hub.poll_jitsi_call_events();

    let urls: Vec<String> = p
        .opened
        .borrow()
        .iter()
        .map(|(_, _, url)| url.clone())
        .collect();
    assert_eq!(urls, [SELF_HOSTED_URL.to_string()]);
    assert!(p.hub.active_call_account().is_none());
    assert!(p.hub.active_stage().is_some());
}

#[test]
fn a_pasted_teams_org_link_starts_the_org_call_as_smart_join_does() {
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    let mut p = pasting_with(two_teams_config());
    let log = Rc::new(RefCell::new(Vec::new()));
    p.hub
        .attach_org_library_call(TeamsOrgLibraryCall::connected(
            AccountId("teams:org:1".into()),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
    let url = "https://teams.microsoft.com/l/meetup-join/org-room";

    p.hub.join_meeting_link(url, 11).expect("Org Call");

    assert!(p.opened.borrow().is_empty(), "no MeetingStage");
    assert!(p.joins.borrow().is_empty(), "Jitsi is not tried");
    assert_eq!(log.borrow().first(), Some(&format!("join:{url}")));
    assert_eq!(
        p.hub
            .call_banner()
            .map(|banner| banner.account_id.0.clone()),
        Some("teams:org:1".to_string())
    );
}

#[test]
fn a_pasted_meet_or_zoom_link_opens_the_meeting_stage_without_trying_jitsi() {
    for url in [
        "https://meet.google.com/abc-defg-hij",
        "https://us02web.zoom.us/j/123456789",
    ] {
        let mut p = pasting();

        p.hub.join_meeting_link(url, 11).expect("MeetingStage");

        assert!(p.joins.borrow().is_empty(), "{url}: Jitsi is not tried");
        let urls: Vec<String> = p
            .opened
            .borrow()
            .iter()
            .map(|(_, _, u)| u.clone())
            .collect();
        assert_eq!(urls, [url.to_string()]);
        assert!(p.hub.active_stage().is_some(), "{url}");
    }
}

#[test]
fn pasted_text_that_is_not_an_http_url_is_refused_and_starts_nothing() {
    for text in [
        "meet.example.org/room",
        "sip:alice@example.org",
        "  ",
        "ftp://x/y",
    ] {
        let mut p = pasting();
        p.hub.resolve_interface_language("en");

        let err = p.hub.join_meeting_link(text, 11).expect_err(text);

        assert_eq!(err.message, "Not a meeting link: paste an http(s) address.");
        assert!(p.joins.borrow().is_empty(), "{text}");
        assert!(p.opened.borrow().is_empty(), "{text}");
        assert!(p.hub.active_call_account().is_none(), "{text}");
    }
}

#[test]
fn the_shell_join_hands_the_pasted_link_to_the_hub() {
    use crate::ui_call_cockpit::dial::submit_meeting_link;
    let mut p = pasting();

    let error = submit_meeting_link(
        &mut p.hub,
        &format!("  {SELF_HOSTED_URL} "),
        crate::controller::MeetingSound::Computer,
        11,
    );

    assert_eq!(error, None);
    assert_eq!(p.joins.borrow().as_slice(), [SELF_HOSTED_URL.to_string()]);
}
