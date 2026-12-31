//! Where the open stream stands, through the **Hub** view (hub-upstream-ui-ports ticket 18).

use super::stream_time::open_group;
use super::*;
use crate::XbabelHubView;
use crate::ui_settings::connect_form_tests::shell;
use gpui::{ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext, point, px, size};
use gpui_kit::{Bounds, Entity, Pixels};

/// Messages `from..to`, each with a height of its own; far more than fit the window.
pub(super) fn messages(from: usize, to: usize) -> Vec<ChatLine> {
    (from..to)
        .map(|at| {
            ChatLine::plain(
                at.to_string(),
                format!("message {at}{}", "\nmore".repeat(at % 3)),
            )
        })
        .collect()
}

pub(super) struct Stream<'a> {
    pub(super) view: Entity<XbabelHubView>,
    pub(super) window: &'a mut VisualTestContext,
}

impl<'a> Stream<'a> {
    fn open(app: &'a mut TestAppContext, lines: Vec<ChatLine>) -> Self {
        Self::on(app, open_group(lines))
    }

    /// The view on what `hub` has open.
    pub(super) fn on(app: &'a mut TestAppContext, hub: HubController) -> Self {
        let (view, window) = shell(app, hub);
        window.simulate_resize(size(px(1200.), px(700.)));
        window.run_until_parked();
        Self { view, window }
    }

    /// Changes the **Hub** as a finished load or a click does, and draws.
    pub(super) fn change(&mut self, change: impl FnOnce(&mut HubController)) {
        self.view.update(self.window, |view, cx| {
            change(&mut view.hub);
            cx.notify();
        });
        self.window.run_until_parked();
    }

    pub(super) fn lines(&mut self, change: impl FnOnce(&mut Vec<ChatLine>)) {
        self.change(|hub| change(&mut hub.open_thread.as_mut().expect("open").lines));
    }

    fn bounds(&mut self, selector: &'static str) -> Bounds<Pixels> {
        self.window.debug_bounds(selector).expect(selector)
    }

    pub(super) fn message(&mut self, id: usize) -> Bounds<Pixels> {
        self.bounds(Box::leak(format!("stream-message-{id}").into_boxed_str()))
    }

    pub(super) fn shows(&mut self, id: usize) -> bool {
        let (scroll, message) = (self.bounds("stream-scroll"), self.message(id));
        message.top() >= scroll.top() && message.bottom() <= scroll.bottom()
    }

    /// Turns the wheel over the stream; a positive `up` shows older messages.
    pub(super) fn wheel(&mut self, up: f32) {
        let position = self.bounds("stream-scroll").center();
        self.window.simulate_event(ScrollWheelEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(up))),
            ..Default::default()
        });
        self.window.run_until_parked();
    }
}

#[test]
fn an_opened_conversation_shows_its_newest_message() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::open(&mut app, messages(0, 60));
    assert!(stream.shows(59));
    assert!(!stream.shows(0));
}

#[test]
fn a_history_that_arrives_after_the_opening_shows_its_newest_message() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::open(&mut app, messages(59, 60));
    stream.lines(|lines| *lines = messages(0, 80));
    assert!(stream.shows(79));
}

#[test]
fn another_conversation_takes_no_position_over() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::open(&mut app, messages(0, 60));
    stream.wheel(400.);
    assert!(!stream.shows(59));
    stream.change(|hub| {
        let open = hub.open_thread.as_mut().expect("open");
        open.conversation_id = "G2".into();
        open.lines = messages(0, 70);
    });
    assert!(stream.shows(69));
}

#[test]
fn a_conversation_that_is_opened_again_shows_its_newest_message() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::open(&mut app, messages(0, 60));
    stream.wheel(400.);
    stream.change(|hub| hub.close_thread());
    stream.change(|hub| {
        hub.open_conversation("G1").expect("open");
        hub.settle_open_history();
    });
    assert!(stream.shows(59));
}

#[test]
fn an_arriving_message_scrolls_into_view_when_the_newest_one_was() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::open(&mut app, messages(0, 60));
    stream.lines(|lines| lines.extend(messages(60, 63)));
    assert!(stream.shows(62));
}

#[test]
fn an_arriving_message_moves_nothing_while_the_reader_is_further_up() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::open(&mut app, messages(0, 60));
    stream.wheel(400.);
    let before = stream.message(48);
    stream.lines(|lines| lines.extend(messages(60, 63)));
    assert_eq!(stream.message(48), before);
    stream.wheel(-5000.);
    assert!(stream.shows(62), "back at the end");
    stream.lines(|lines| lines.extend(messages(63, 64)));
    assert!(stream.shows(63), "and following again");
}

#[test]
fn an_own_sent_message_scrolls_into_view_from_any_position() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::open(&mut app, messages(0, 60));
    stream.wheel(400.);
    stream.change(|hub| hub.submit_open_composer("G1", "mine").expect("send"));
    let last = stream.view.update(stream.window, |view, _| {
        let lines = &view.hub.open_thread().expect("open").lines;
        assert_eq!(lines.last().expect("sent").body, "mine");
        lines.last().expect("sent").id.clone()
    });
    let selector: &'static str = Box::leak(format!("stream-message-{last}").into_boxed_str());
    let (scroll, sent) = (stream.bounds("stream-scroll"), stream.bounds(selector));
    assert!(sent.bottom() <= scroll.bottom(), "{sent:?} in {scroll:?}");
}

#[test]
fn older_messages_leave_the_message_being_read_in_place() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::open(&mut app, messages(30, 60));
    stream.wheel(5000.);
    let before = stream.message(31);
    stream.lines(|lines| {
        lines.splice(0..0, messages(0, 30));
    });
    assert_eq!(stream.message(31), before);
}

#[test]
fn a_reload_after_older_messages_leaves_the_message_being_read_in_place() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::open(&mut app, messages(30, 60));
    stream.change(|hub| {
        let account_id = hub.selected_conversation_account.clone().expect("account");
        hub.hold_older_lines(&account_id, "G1", messages(0, 30));
    });
    stream.wheel(5000.);
    stream.wheel(-300.);
    let before = stream.message(12);
    assert!(stream.shows(12));
    stream.change(|hub| {
        hub.retry_open_history();
        hub.settle_open_history();
    });
    assert_eq!(stream.message(12), before);
}

#[test]
fn a_message_that_grows_keeps_the_newest_one_in_view_or_the_reader_in_place() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::open(&mut app, messages(0, 60));
    // As a picture that finished loading does.
    let grow = |lines: &mut Vec<ChatLine>, at: usize| lines[at].body.push_str("\n1\n2\n3\n4\n5");
    stream.lines(|lines| grow(lines, 57));
    assert!(stream.shows(59));
    stream.wheel(400.);
    let before = stream.message(46);
    stream.lines(|lines| grow(lines, 10));
    assert_eq!(stream.message(46), before);
}

#[test]
fn unfolding_a_message_at_the_end_keeps_its_start_where_it_was() {
    let mut app = TestAppContext::single();
    let mut lines = messages(0, 60);
    lines.push(ChatLine::plain("60", "long\n".repeat(80)));
    let mut stream = Stream::open(&mut app, lines);
    let before = stream.message(60).top();
    let folded = stream.message(60).size.height;
    let more = stream.bounds("stream-show-more-60").center();
    stream
        .window
        .simulate_click(more, gpui::Modifiers::default());
    stream.window.run_until_parked();
    assert_eq!(stream.message(60).top(), before);
    assert!(stream.message(60).size.height > folded * 2., "it unfolded");
    assert!(stream.window.debug_bounds("stream-show-more-60").is_none());
}

#[test]
fn an_unfolded_message_stays_unfolded_when_older_messages_load() {
    let mut app = TestAppContext::single();
    let mut lines = messages(30, 60);
    lines.push(ChatLine::plain("60", "long\n".repeat(80)));
    let mut stream = Stream::open(&mut app, lines);
    let more = stream.bounds("stream-show-more-60").center();
    stream
        .window
        .simulate_click(more, gpui::Modifiers::default());
    stream.window.run_until_parked();
    let unfolded = stream.message(60);
    stream.lines(|lines| {
        lines.splice(0..0, messages(0, 30));
    });
    assert_eq!(stream.message(60), unfolded);
}
