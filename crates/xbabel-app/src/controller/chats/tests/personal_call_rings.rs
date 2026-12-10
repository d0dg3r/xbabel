//! A Personal ring and a Personal call end come from page reads that run in the background;
//! the Hub takes what they finished on every tick (network-off-the-hub-tick 06).

use std::cell::{Cell, RefCell};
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
    /// The page does not list the **Conversation** it should call.
    refuse_place: Rc<Cell<bool>>,
    /// The page shows no mic button.
    refuse_mic: Rc<Cell<bool>>,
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

    fn place_on_page(
        &mut self,
        conversation_id: &str,
        _media: xbabel_core::CallStartMedia,
    ) -> Result<(), ProviderError> {
        if self.refuse_place.get() {
            return Err(ProviderError::new(
                "Personal page does not list this Conversation, so it cannot call it",
            ));
        }
        self.calls
            .borrow_mut()
            .push(format!("page:place {conversation_id}"));
        Ok(())
    }
    fn park_off_chat(&mut self) -> Result<(), ProviderError> {
        self.calls.borrow_mut().push("page:park".to_owned());
        Ok(())
    }
    fn press_mic(&mut self, muted: bool) -> Result<(), ProviderError> {
        if self.refuse_mic.get() {
            return Err(ProviderError::new(
                "Personal page shows no mic control for this Call",
            ));
        }
        self.calls
            .borrow_mut()
            .push(format!("page:mic muted={muted}"));
        Ok(())
    }
}

struct PersonalOnPage {
    hub: HubController,
    personal: AccountId,
    answers: HeldPageAnswers,
    calls: Rc<RefCell<Vec<String>>>,
    refuse_place: Rc<Cell<bool>>,
    refuse_mic: Rc<Cell<bool>>,
}

fn personal_call_on_page() -> PersonalOnPage {
    personal_call_on_a_page(false)
}

fn personal_call_on_a_page(refuses_chat_ids_as_conv: bool) -> PersonalOnPage {
    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let calls = Rc::new(RefCell::new(Vec::new()));
    let refuse_place = Rc::new(Cell::new(false));
    let refuse_mic = Rc::new(Cell::new(false));
    let (reads, answers) = held_personal_page_reads();
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(RecordingPage {
            calls: Rc::clone(&calls),
            refuses_chat_ids_as_conv,
            refuse_place: Rc::clone(&refuse_place),
            refuse_mic: Rc::clone(&refuse_mic),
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
        refuse_place,
        refuse_mic,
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
fn hanging_up_a_placed_personal_call_presses_leave_on_the_page_and_posts_nothing() {
    let mut on_page = personal_call_on_page();
    on_page.hub.set_context_filter(ContextFilter::Personal);
    place_to_mia(&mut on_page);

    let hung_up = on_page.hub.hangup_call(&on_page.personal);

    let calls = on_page.calls.borrow().join("\n");
    assert!(hung_up.is_ok(), "Auflegen failed: {hung_up:?}, got {calls}");
    assert!(
        calls.lines().any(|line| line == "Hang up"),
        "Auflegen presses Hang up or Leave on the page that placed the Call, got {calls}"
    );
    assert!(
        !calls.contains("POST "),
        "Auflegen posts no conv leave from Rust, got {calls}"
    );
    assert!(on_page.hub.call_banner().is_none());
}

/// The page actions after the last `label` press.
fn page_actions_after(calls: &Rc<RefCell<Vec<String>>>, label: &str) -> Vec<String> {
    let calls = calls.borrow();
    let pressed = calls.iter().rposition(|call| call == label).unwrap_or(0);
    calls[pressed..].to_vec()
}

#[test]
fn hanging_up_a_placed_personal_call_parks_the_page_on_notes() {
    let mut on_page = personal_call_on_page();
    on_page.hub.set_context_filter(ContextFilter::Personal);
    place_to_mia(&mut on_page);

    on_page
        .hub
        .hangup_call(&on_page.personal)
        .expect("Auflegen presses Hang up on the page");

    let after = page_actions_after(&on_page.calls, "Hang up");
    assert!(
        after.iter().any(|call| call == "page:park"),
        "after Auflegen the page leaves Mia's chat for «Notes», got {after:?}"
    );
}

/// Places a Personal 1:1 to Mia on the page and lets the page report that it dials.
fn placed_and_dialing() -> PersonalOnPage {
    let mut on_page = personal_call_on_page();
    on_page.hub.set_context_filter(ContextFilter::Personal);
    place_to_mia(&mut on_page);
    on_page
        .answers
        .answer_controls(Some(PageCallControls::Dialing));
    on_page
}

#[test]
fn a_placed_personal_call_shows_connected_once_the_page_is_in_the_call_after_dialing() {
    let mut on_page = placed_and_dialing();
    on_page
        .answers
        .answer_controls(Some(PageCallControls::InCall));

    let deadline = Instant::now() + Duration::from_secs(5);
    while on_page.hub.call_banner().map(|banner| banner.state) != Some(CallState::Connected) {
        assert!(
            Instant::now() < deadline,
            "the page never connected the placed Call"
        );
        on_page.hub.poll_calls(9);
        on_page.hub.follow_call_state();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(on_page.hub.active_stage().is_none());
}

#[test]
fn a_placed_personal_call_ends_when_the_page_stops_dialing() {
    let mut on_page = placed_and_dialing();
    on_page
        .answers
        .answer_controls(Some(PageCallControls::Gone));

    tick_until(&mut on_page.hub, |hub| hub.call_banner().is_none());

    assert!(on_page.hub.active_call_account().is_none());
}

#[test]
fn an_answered_personal_call_the_page_ends_parks_the_page_on_notes() {
    let mut on_page = personal_call_on_page();
    ring_from_page(&mut on_page);
    on_page
        .hub
        .answer_call(&on_page.personal)
        .expect("Annehmen presses Accept on the ringing page");
    on_page
        .answers
        .answer_controls(Some(PageCallControls::InCall));
    on_page
        .answers
        .answer_controls(Some(PageCallControls::Gone));

    tick_until(&mut on_page.hub, |hub| hub.call_banner().is_none());

    let calls = on_page.calls.borrow().join("\n");
    assert!(
        calls.lines().any(|line| line == "page:park"),
        "once the page ends the Call it leaves Ada's chat for «Notes», got {calls}"
    );
}

#[test]
fn a_personal_call_the_page_cannot_place_shows_the_error_and_no_stage() {
    let mut on_page = personal_call_on_page();
    on_page.hub.set_context_filter(ContextFilter::Personal);
    on_page.refuse_place.set(true);
    let rows = on_page
        .hub
        .search_directory_in_context("Mia")
        .expect("Personal directory search");

    let placed = on_page.hub.call_directory_person(
        &rows[0].directory_person,
        xbabel_core::CallStartMedia::Audio,
    );

    assert!(placed.is_err());
    assert_eq!(
        on_page.hub.chat_error(),
        Some("Personal page does not list this Conversation, so it cannot call it")
    );
    assert!(on_page.hub.call_banner().is_none());
    assert!(on_page.hub.active_stage().is_none());
}

/// Rings Ada in from the page, answers, and waits until the page is in the **Call**.
fn connected_on_page() -> PersonalOnPage {
    let mut on_page = personal_call_on_page();
    ring_from_page(&mut on_page);
    on_page
        .hub
        .answer_call(&on_page.personal)
        .expect("Annehmen presses Accept on the ringing page");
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
    on_page
}

#[test]
fn muting_a_personal_call_presses_the_page_mic_and_the_call_surface_shows_muted() {
    let mut on_page = connected_on_page();

    let muted = on_page.hub.toggle_mute(&on_page.personal);

    let calls = on_page.calls.borrow().join("\n");
    assert_eq!(muted.ok(), Some(true), "Stumm failed, got {calls}");
    assert!(
        calls.lines().any(|line| line == "page:mic muted=true"),
        "Stumm presses the mic button on the page that holds the Call, got {calls}"
    );
    assert!(on_page.hub.is_call_muted());
    assert_eq!(on_page.hub.call_mute_toggle_label(), "Stumm aufheben");
}

#[test]
fn a_personal_mute_the_page_cannot_press_stays_unmuted_and_shows_the_error() {
    let mut on_page = connected_on_page();
    on_page.refuse_mic.set(true);

    let muted = on_page.hub.toggle_mute(&on_page.personal);

    assert!(muted.is_err());
    assert!(!on_page.hub.is_call_muted());
    assert_eq!(on_page.hub.call_mute_toggle_label(), "Stumm");
    assert_eq!(
        on_page.hub.chat_error(),
        Some("Personal page shows no mic control for this Call")
    );
}
