//! A Personal ring and a Personal call end come from page reads that run in the background;
//! the Hub takes what they finished on every tick (network-off-the-hub-tick 06).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use xbabel_teams::personal_call::{
    HeldPageAnswers, LivePersonalCallTransport, PageCallControls, PersonalPageExchange,
    TeamsPersonalLibraryCall, held_personal_page_reads,
};

use super::*;

/// Records every page exchange and hands out a TURN grant.
struct RecordingPage {
    calls: Rc<RefCell<Vec<String>>>,
    /// Answer like Skype flightproxy for a `conv/…` id it does not know: HTTP 404.
    refuses_chat_ids_as_conv: bool,
    /// Flightproxy is down for every `…/leave`, also the **Call**'s own.
    refuses_every_leave: bool,
}

/// The **Call**'s own `conv` id, as the `cpconv` answer hands it out.
const PLACED_CALL_LEAVE: &str =
    "https://conv-euno-06-prod-aks.conv.skype.com/conv/PLACED-CALL-1/leave";

/// The shape of a `cpconv` 201 answer (spike capture 2026-12-06: `state.isMultiParty`,
/// link keys `leave`, `mute`, `updateEndpointState`). The links name the conv backend host.
fn cpconv_answer() -> serde_json::Value {
    serde_json::json!({
        "state": { "isMultiParty": false },
        "links": {
            "leave": PLACED_CALL_LEAVE,
            "mute": "https://conv-euno-06-prod-aks.conv.skype.com/conv/PLACED-CALL-1/mute",
            "updateEndpointState":
                "https://conv-euno-06-prod-aks.conv.skype.com/conv/PLACED-CALL-1/updateEndpointState"
        }
    })
}

impl PersonalPageExchange for RecordingPage {
    fn exchange(
        &mut self,
        method: &str,
        url: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, ProviderError> {
        self.calls
            .borrow_mut()
            .push(format!("{method} {url} {body}"));
        if url == "https://edge.skype.com/trap/tokens" {
            return Ok(serde_json::json!({
                "tokens": [{ "realm": "edge.skype.com", "username": "turn-user" }]
            }));
        }
        if self.refuses_chat_ids_as_conv && url.contains("/conv.skype.com/conv/19%3A") {
            return Err(ProviderError::new("Personal signalling answered HTTP 404"));
        }
        if self.refuses_every_leave && url.ends_with("/leave") {
            return Err(ProviderError::new("Personal signalling answered HTTP 503"));
        }
        if url == "https://api.flightproxy.skype.com/api/v2/cpconv" {
            return Ok(cpconv_answer());
        }
        Ok(serde_json::json!({}))
    }

    fn accept_ringing(&mut self, label: &str) -> Result<(), ProviderError> {
        self.calls.borrow_mut().push(format!("page:{label}"));
        Ok(())
    }

    fn press_call_control(&mut self, label: &str) -> Result<(), ProviderError> {
        self.calls.borrow_mut().push(label.to_owned());
        Ok(())
    }
}

struct PersonalOnPage {
    hub: HubController,
    personal: AccountId,
    answers: HeldPageAnswers,
    calls: Rc<RefCell<Vec<String>>>,
}

fn personal_call_on_page() -> PersonalOnPage {
    personal_call_on_a_page(false)
}

fn personal_call_on_a_page(refuses_chat_ids_as_conv: bool) -> PersonalOnPage {
    personal_call_on_a_flightproxy(refuses_chat_ids_as_conv, false)
}

fn personal_call_on_a_flightproxy(
    refuses_chat_ids_as_conv: bool,
    refuses_every_leave: bool,
) -> PersonalOnPage {
    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let (reads, answers) = held_personal_page_reads();
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
            refuses_chat_ids_as_conv,
            refuses_every_leave,
        })));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        LivePersonalCallTransport::on_page(page).with_page_reads(reads),
    ));
    PersonalOnPage {
        hub,
        personal,
        answers,
        calls,
    }
}

fn ada_frame() -> serde_json::Value {
    serde_json::json!({
        "participants": {
            "from": { "id": "8:live:ada", "displayName": "Ada" }
        },
        "groupChat": { "threadId": "19:me-personal_ada@unq.gbl.spaces" },
        "turnPassword": "TURN-PASSWORD-FAKE"
    })
}

/// Ticks until `done`; the page reads finish in the background meanwhile.
fn tick_until(hub: &mut HubController, mut done: impl FnMut(&HubController) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        hub.poll_calls(9);
        if done(hub) {
            return;
        }
        assert!(Instant::now() < deadline, "timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn ring_from_page(on_page: &mut PersonalOnPage) {
    on_page.answers.answer_progress(Some(ada_frame()));
    tick_until(&mut on_page.hub, |hub| hub.incoming_call_banner().is_some());
}

#[test]
fn a_ring_the_personal_page_read_finished_shows_on_the_next_tick() {
    let mut on_page = personal_call_on_page();
    on_page.hub.poll_calls(9);
    assert!(on_page.hub.incoming_call_banner().is_none());

    ring_from_page(&mut on_page);

    assert_eq!(
        on_page
            .hub
            .incoming_call_banner()
            .map(|banner| banner.caller_name),
        Some("Ada".to_string())
    );
}

#[test]
fn the_tick_takes_the_call_page_reads_and_the_round_does_not() {
    let ui_stage = include_str!("../../../ui_stage.rs");
    let hub_tick = include_str!("../../../hub_tick.rs");

    assert!(hub_tick.contains("self.hub.poll_calls("));
    assert!(!ui_stage.contains("self.hub.poll_calls("));
}

#[test]
fn personal_page_progress_shows_the_hub_banner_without_the_turn_password() {
    let mut on_page = personal_call_on_page();

    ring_from_page(&mut on_page);

    let banner = on_page
        .hub
        .incoming_call_banner()
        .expect("a page progress frame uses the Hub banner");
    assert_eq!(banner.caller_name, "Ada");
    assert!(
        !banner.title.contains("TURN-PASSWORD-FAKE"),
        "the banner must not show the TURN password, got {}",
        banner.title
    );
    assert!(on_page.hub.active_stage().is_none());
}

#[test]
fn rejecting_personal_page_progress_stops_the_ring() {
    let mut on_page = personal_call_on_page();
    ring_from_page(&mut on_page);

    on_page
        .hub
        .reject_call(&on_page.personal)
        .expect("Ablehnen stops the Personal ring");

    assert!(on_page.hub.incoming_call_banner().is_none());
    assert_ne!(
        on_page.hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    let posted = on_page.calls.borrow().join("\n");
    assert!(
        posted.lines().any(|line| line == "Decline call"),
        "Ablehnen presses Decline on the ringing page, got {posted}"
    );
    assert!(
        !posted.contains("/conv.skype.com/conv/19%3A"),
        "the chat id is not the Call's conv id, got {posted}"
    );
    assert!(
        !posted.contains("epconv"),
        "Ablehnen must not use the Org route, got {posted}"
    );
}

#[test]
fn answering_personal_page_progress_presses_accept_and_waits_for_the_page() {
    let mut on_page = personal_call_on_page();
    ring_from_page(&mut on_page);

    on_page
        .hub
        .answer_call(&on_page.personal)
        .expect("Annehmen presses Accept on the Personal page");

    assert!(on_page.hub.incoming_call_banner().is_none());
    assert_eq!(
        on_page.hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing),
        "the page has not reported the Call connected yet"
    );
    let posted = on_page.calls.borrow().join("\n");
    assert!(
        posted.contains("page:Accept with audio"),
        "Annehmen presses Accept on the Personal page, got {posted}"
    );
    assert!(
        !posted.contains("epconv") && !posted.contains("TURN-PASSWORD-FAKE"),
        "Annehmen stays off the Org route and out of the TURN password, got {posted}"
    );
    assert!(on_page.hub.active_stage().is_none());
}

#[test]
fn answering_a_personal_ring_presses_accept_on_the_page_when_flightproxy_refuses_the_chat_id() {
    let mut on_page = personal_call_on_a_page(true);
    ring_from_page(&mut on_page);

    let answered = on_page.hub.answer_call(&on_page.personal);

    let pressed = on_page.calls.borrow().join("\n");
    assert!(
        pressed.contains("page:Accept with audio"),
        "Annehmen must press Accept on the Personal page, got {pressed}"
    );
    assert!(answered.is_ok(), "Annehmen failed: {answered:?}");
}

#[test]
fn a_call_end_the_page_read_finished_ends_the_call_on_the_next_tick() {
    let mut on_page = personal_call_on_page();
    ring_from_page(&mut on_page);
    on_page
        .answers
        .answer_controls(Some(PageCallControls::Ringing));
    on_page
        .answers
        .answer_controls(Some(PageCallControls::Gone));

    tick_until(&mut on_page.hub, |hub| hub.call_banner().is_none());

    assert!(on_page.hub.incoming_call_banner().is_none());
    assert!(on_page.hub.active_call_account().is_none());
}

/// A recording Chromium runtime for the Personal **Session**; nothing is spawned.
fn attach_recording_runtime(
    hub: &mut HubController,
) -> (xbabel_core::RecordingProcessSpawner, tempfile::TempDir) {
    use std::sync::{Arc, Mutex};
    use xbabel_core::{ChromiumProfileLock, RecordingProcessSpawner};
    use xbabel_teams::session::TeamsSessionManager;

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let profiles = tempfile::tempdir().expect("profiles");
    hub.attach_teams_runtime(TeamsSessionManager::with_runtime(
        profiles.path().to_path_buf(),
        Arc::new(Mutex::new(ChromiumProfileLock::default())),
        Box::new(spawn.clone()),
        Duration::ZERO,
    ));
    (spawn, profiles)
}

#[test]
fn answering_a_personal_ring_keeps_the_call_on_the_windowless_page() {
    let mut on_page = personal_call_on_page();
    let (spawn, _profiles) = attach_recording_runtime(&mut on_page.hub);
    ring_from_page(&mut on_page);

    on_page
        .hub
        .answer_call(&on_page.personal)
        .expect("Annehmen presses Accept on the ringing page");

    assert!(
        spawn.commands().is_empty(),
        "Annehmen must not relaunch the Personal Session; the ringing page holds the Call, got {:?}",
        spawn.commands()
    );
    assert_eq!(
        on_page.hub.live_ports.get(&on_page.personal).copied(),
        Some(9223),
        "the Call stays on the page that rang"
    );
}

#[test]
fn an_answered_personal_ring_shows_connected_only_once_the_page_is_in_the_call() {
    let mut on_page = personal_call_on_page();
    ring_from_page(&mut on_page);
    on_page
        .hub
        .answer_call(&on_page.personal)
        .expect("Annehmen presses Accept on the ringing page");
    assert_ne!(
        on_page.hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected),
        "pressing Accept is not yet a connected Call"
    );

    on_page
        .answers
        .answer_controls(Some(PageCallControls::InCall));
    let deadline = Instant::now() + Duration::from_secs(5);
    while on_page.hub.call_banner().map(|banner| banner.state) != Some(CallState::Connected) {
        assert!(
            Instant::now() < deadline,
            "the page never connected the Call"
        );
        on_page.hub.poll_calls(9);
        on_page.hub.follow_call_state();
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn hanging_up_an_answered_personal_ring_presses_hang_up_on_the_page_that_holds_it() {
    let mut on_page = personal_call_on_a_page(true);
    ring_from_page(&mut on_page);
    on_page
        .hub
        .answer_call(&on_page.personal)
        .expect("Annehmen presses Accept on the ringing page");

    let hung_up = on_page.hub.hangup_call(&on_page.personal);

    let pressed = on_page.calls.borrow().join("\n");
    assert!(
        pressed.lines().any(|line| line == "Hang up"),
        "Auflegen must press Hang up on the Personal page, got {pressed}"
    );
    assert!(hung_up.is_ok(), "Auflegen failed: {hung_up:?}");
    assert!(on_page.hub.call_banner().is_none());
}

#[test]
fn an_answered_personal_ring_survives_the_page_showing_no_controls_before_it_is_in_the_call() {
    let mut on_page = personal_call_on_page();
    ring_from_page(&mut on_page);
    on_page
        .hub
        .answer_call(&on_page.personal)
        .expect("Annehmen presses Accept on the ringing page");

    // Live 2026-12-09: right after Accept the page shows no call controls for ~2 s, then Leave.
    on_page
        .answers
        .answer_controls(Some(PageCallControls::Ringing));
    on_page
        .answers
        .answer_controls(Some(PageCallControls::Gone));
    on_page
        .answers
        .answer_controls(Some(PageCallControls::InCall));
    let deadline = Instant::now() + Duration::from_secs(5);
    while on_page.hub.call_banner().map(|banner| banner.state) != Some(CallState::Connected) {
        assert!(
            on_page.hub.call_banner().is_some(),
            "the Hub dropped the Call while the page was still connecting"
        );
        assert!(
            Instant::now() < deadline,
            "the page never connected the Call"
        );
        on_page.hub.poll_calls(9);
        on_page.hub.follow_call_state();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Places a Personal 1:1 to Mia from the **Hub**, as Anrufen in the directory does.
fn place_to_mia(on_page: &mut PersonalOnPage) {
    let rows = on_page
        .hub
        .search_directory_in_context("Mia")
        .expect("Personal directory search");
    on_page
        .hub
        .call_directory_person(
            &rows[0].directory_person,
            xbabel_core::CallStartMedia::Audio,
        )
        .expect("Anrufen places the Personal Call");
}

#[test]
fn hanging_up_a_placed_personal_call_leaves_the_calls_own_conv_not_the_chat() {
    let mut on_page = personal_call_on_a_page(true);
    on_page.hub.set_context_filter(ContextFilter::Personal);
    place_to_mia(&mut on_page);

    let hung_up = on_page.hub.hangup_call(&on_page.personal);

    let posted = on_page.calls.borrow().join("\n");
    assert!(
        hung_up.is_ok(),
        "Auflegen failed: {hung_up:?}, got {posted}"
    );
    assert!(
        posted.contains(
            "POST https://api.flightproxy.skype.com/api/v2/cp/conv-euno-06-prod-aks.conv.skype.com/conv/PLACED-CALL-1/leave"
        ),
        "Auflegen leaves the Call the cpconv answer named, through flightproxy, got {posted}"
    );
    assert!(
        !posted.contains("/conv.skype.com/conv/19%3A"),
        "the chat id is not the Call's conv id, got {posted}"
    );
    assert!(on_page.hub.call_banner().is_none());
}

#[test]
fn hanging_up_a_placed_personal_call_still_tries_the_page_when_the_leave_post_fails() {
    let mut on_page = personal_call_on_a_flightproxy(true, true);
    on_page.hub.set_context_filter(ContextFilter::Personal);
    place_to_mia(&mut on_page);

    let hung_up = on_page.hub.hangup_call(&on_page.personal);

    let posted = on_page.calls.borrow().join("\n");
    assert!(
        posted.contains("conv/PLACED-CALL-1/leave"),
        "Auflegen tries the Call's own leave first, got {posted}"
    );
    assert!(
        posted.lines().any(|line| line == "Hang up"),
        "a failing leave post must not stop Auflegen before it presses Hang up on the page, got {posted}"
    );
    assert!(
        hung_up.is_err(),
        "the leave post failed, so the Hub must not claim the other side was left"
    );
}
