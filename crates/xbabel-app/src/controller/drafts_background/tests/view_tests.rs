//! The same requests through the **Hub** view: a click on the control, then ticks.

use super::*;
use crate::XbabelHubView;
use crate::ui_settings::connect_form_tests::shell;
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use gpui_kit::Entity;

const SUMMARY: &str = "event-babelfish-summary";

/// The calendar with «ev-1» in its inspector.
fn calendar() -> Held {
    let mut held = held();
    held.hub
        .set_interface_language(InterfaceLanguage::German)
        .expect("language");
    held.hub.set_section(HubSection::Calendar);
    held.hub.select_event("ev-1");
    held
}

fn click_summary(window: &mut VisualTestContext) {
    let bounds = window.debug_bounds(SUMMARY).expect("the control is drawn");
    window.simulate_click(bounds.center(), Modifiers::default());
    window.run_until_parked();
}

fn tick_until_answered(view: &Entity<XbabelHubView>, window: &mut VisualTestContext) {
    for _ in 0..500 {
        view.update(window, |view, cx| view.hub_tick(1, cx));
        window.run_until_parked();
        if view.update(window, |view, _| !view.hub.babelfish_busy()) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("no answer within five seconds");
}

#[test]
fn a_click_starts_and_the_tick_opens_the_draft() {
    let Held {
        hub,
        answers,
        asked,
    } = calendar();
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub);
    click_summary(window);
    asked.recv_timeout(Duration::from_secs(5)).expect("asked");
    view.update(window, |view, cx| {
        assert!(view.hub.babelfish_busy());
        view.hub_tick(1, cx);
        assert_eq!(view.hub.section(), HubSection::Calendar);
        view.stage_status = Some("another message".into());
        cx.notify();
    });
    window.run_until_parked();

    // The control stands back: this click changes nothing.
    click_summary(window);
    view.update(window, |view, _| {
        assert_eq!(view.stage_status.as_deref(), Some("another message"));
    });

    answers.send(Ok("short".into())).expect("model waits");
    tick_until_answered(&view, window);
    view.update(window, |view, _| {
        assert_eq!(view.hub.section(), HubSection::Drafts);
        let shown = view.hub.selected_draft_preview().expect("preview");
        assert_eq!(shown.as_deref(), Some("short"));
        assert_eq!(view.stage_status, None);
    });
    assert!(window.debug_bounds("draft-discard").is_some());
}

#[test]
fn a_failure_shows_its_sentence_where_the_user_is() {
    let Held { hub, answers, .. } = calendar();
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub);
    click_summary(window);
    answers
        .send(Err(BabelfishError::new(xbabel_babelfish::OLLAMA_TIMED_OUT)))
        .expect("model waits");
    tick_until_answered(&view, window);
    view.update(window, |view, _| {
        assert_eq!(view.hub.section(), HubSection::Calendar);
        assert_eq!(
            view.stage_status.as_deref(),
            Some("Babelfish hat nicht rechtzeitig geantwortet.")
        );
    });
}

/// A draft of another **Context** is not in the list the user sees, so nothing jumps there.
#[test]
fn a_draft_of_a_context_that_is_filtered_out_says_where_it_is() {
    let Held { hub, answers, .. } = calendar();
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub);
    click_summary(window);
    view.update(window, |view, _| {
        view.hub.set_context_filter(ContextFilter::Personal);
    });
    answers.send(Ok("short".into())).expect("model waits");
    tick_until_answered(&view, window);
    view.update(window, |view, _| {
        assert_eq!(view.hub.section(), HubSection::Calendar);
        assert_eq!(
            view.stage_status.as_deref(),
            Some("Der Entwurf von Babelfish liegt im Kontext «Arbeit».")
        );
    });
}

#[test]
fn a_selected_draft_of_another_context_has_no_buttons() {
    let mut held = calendar();
    held.hub.start_open_conversation_summary().expect("start");
    held.answers.send(Ok("short".into())).expect("model waits");
    let draft = held.hub.settle_babelfish().expect("draft");
    held.hub.select_draft(Some(&draft.id));
    held.hub.set_section(HubSection::Drafts);
    held.hub.set_context_filter(ContextFilter::Personal);
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, held.hub);
    assert!(window.debug_bounds("draft-discard").is_none());
    view.update(window, |view, cx| {
        view.hub.set_context_filter(ContextFilter::Work);
        cx.notify();
    });
    window.run_until_parked();
    assert!(window.debug_bounds("draft-discard").is_some());
}
