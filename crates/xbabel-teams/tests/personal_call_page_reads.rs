//! The Personal call page reads run off the caller (network-off-the-hub-tick 06).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use xbabel_core::{AccountId, CallProvider, ProviderError};
use xbabel_teams::personal_call::{
    HeldPageAnswers, LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
    held_personal_page_reads,
};

struct QuietPage;

impl PersonalPageExchange for QuietPage {
    fn exchange(
        &mut self,
        _method: &str,
        _url: &str,
        _body: &serde_json::Value,
    ) -> Result<serde_json::Value, ProviderError> {
        Ok(serde_json::json!({}))
    }
}

fn personal_call() -> (
    TeamsPersonalLibraryCall<LivePersonalCallTransport>,
    HeldPageAnswers,
) {
    let (reads, answers) = held_personal_page_reads();
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(QuietPage)));
    let call = TeamsPersonalLibraryCall::with_transport(
        AccountId("teams-personal".into()),
        LivePersonalCallTransport::on_page(page).with_page_reads(reads),
    );
    (call, answers)
}

#[test]
fn taking_an_incoming_offer_returns_while_the_page_holds_its_answer() {
    let (mut call, _answers) = personal_call();

    let started = Instant::now();
    let offer = call.take_incoming_offer();

    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(offer.is_none());
}

#[test]
fn asking_whether_the_page_call_ended_returns_while_the_page_holds_its_answer() {
    let (mut call, _answers) = personal_call();

    let started = Instant::now();
    let ended = call.page_call_ended();

    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(!ended);
}

fn wait_until(mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < deadline, "timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_progress_frame_the_background_read_finished_is_the_offer_of_the_next_take() {
    let (mut call, answers) = personal_call();
    answers.answer_progress(Some(serde_json::json!({
        "participants": { "from": { "id": "8:live:ada", "displayName": "Ada" } }
    })));
    assert!(call.take_incoming_offer().is_none());

    let mut offer = None;
    wait_until(|| {
        offer = call.take_incoming_offer();
        offer.is_some()
    });

    let offer = offer.expect("offer");
    assert_eq!(offer.caller.id, "8:live:ada");
    assert_eq!(offer.caller.display_name, "Ada");
}

#[test]
fn a_progress_read_still_running_is_not_started_again() {
    let (mut call, answers) = personal_call();

    call.take_incoming_offer();
    wait_until(|| answers.progress_reads() == 1);
    call.take_incoming_offer();
    call.take_incoming_offer();
    std::thread::sleep(Duration::from_millis(50));

    assert_eq!(answers.progress_reads(), 1);
}
