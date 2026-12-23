//! Where the open stream stands: at its newest message until the reader scrolls up, then at the
//! message they read, whatever arrives, loads or grows around it.
//!
//! The place is set between layout and paint of the same frame. Only then are the new heights
//! known, and a frame later the stream would visibly jump.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use crate::gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, ScrollHandle, Stateful, StatefulInteractiveElement, Window,
    point, px,
};

/// How near to its end the stream counts as standing at the newest message.
const AT_NEWEST: Pixels = px(1.);

/// How much of the stream shows above a linked message.
const ABOVE_LINKED: Pixels = px(48.);

/// What the stream view keeps between frames.
#[derive(Default)]
pub(crate) struct StreamUiState {
    pub(crate) copied_code_block_id: Option<String>,
    /// The messages the reader unfolded.
    pub(crate) expanded_messages: HashSet<String>,
    pub(crate) scroll: StreamScroll,
}

/// The scroll of the stream, kept between frames.
#[derive(Clone, Default)]
pub(crate) struct StreamScroll(Rc<Kept>);

#[derive(Default)]
struct Kept {
    handle: ScrollHandle,
    last: RefCell<LastFrame>,
    /// Layout of this frame's message rows, in their order.
    rows: RefCell<Vec<(String, LayoutId)>>,
}

/// What the last frame showed.
#[derive(Default)]
struct LastFrame {
    /// Which opening of which row it was.
    opening: Option<String>,
    rows: Vec<Row>,
    /// The next frame keeps its place even at the newest message.
    hold: bool,
    /// The message the next frame that has it scrolls to.
    show: Option<String>,
}

/// A message row; `top` and `bottom` count from the top of the content.
struct Row {
    message_id: String,
    top: Pixels,
    bottom: Pixels,
}

impl Row {
    fn height(&self) -> Pixels {
        self.bottom - self.top
    }
}

/// How far to scroll so that `now` stands where the reader had `last` at `offset`. The first
/// message in view keeps its start. `None` when no message in view is left.
fn kept_offset(last: &[Row], offset: Pixels, now: &[Row]) -> Option<Pixels> {
    let mut in_view = last
        .iter()
        .enumerate()
        .filter(|(_, row)| row.bottom + offset > px(0.))
        .filter_map(|(was_at, row)| {
            let at = now
                .iter()
                .position(|new| new.message_id == row.message_id)?;
            Some((was_at, row, at))
        });
    let first = in_view.next()?;
    let (was_at, row, at) = first;
    // Older messages above can join its group: it loses its author line, and what stands below
    // it is what must not move.
    let regrouped = at > was_at && now[at].height() != row.height();
    let (_, row, at) = regrouped
        .then(|| in_view.find(|(_, row, at)| now[*at].height() == row.height()))
        .flatten()
        .unwrap_or(first);
    Some(row.top + offset - now[at].top)
}

impl StreamScroll {
    /// No stream is shown: the next one opens at its newest message.
    pub(super) fn close(&self) {
        self.0.last.replace(LastFrame::default());
    }

    /// The reader unfolds a message: what grows then does not push it away.
    pub(super) fn hold(&self) {
        self.0.last.borrow_mut().hold = true;
    }

    /// The next frame shows the message `message_id`, wherever the reader stands.
    pub(super) fn show(&self, message_id: String) {
        self.0.last.borrow_mut().show = Some(message_id);
    }

    /// `row` shows the message `message_id`.
    pub(super) fn row(&self, message_id: &str, row: impl IntoElement) -> AnyElement {
        StreamRow {
            message_id: message_id.to_owned(),
            row: row.into_any_element(),
            scroll: self.clone(),
        }
        .into_any_element()
    }

    /// `frame` scrolls the rows of `opening`, a new name for each time a row is opened. `sending` are the messages the user sends
    /// right now: a new one of them comes into view from any place.
    pub(super) fn stream(
        &self,
        opening: &str,
        sending: Vec<String>,
        frame: Stateful<Div>,
    ) -> AnyElement {
        StreamFrame {
            opening: opening.to_owned(),
            sending,
            frame: frame
                .overflow_y_scroll()
                .track_scroll(&self.0.handle)
                .into_any_element(),
            scroll: self.clone(),
        }
        .into_any_element()
    }

    /// Whether this frame shows the newest message, whatever the reader saw before.
    fn shows_newest(&self, opening: &str, sending: &[String]) -> bool {
        let last = self.0.last.borrow();
        let new = |id: &String| last.rows.iter().all(|row| row.message_id != *id);
        let at_newest = self.0.handle.max_offset().y + self.0.handle.offset().y <= AT_NEWEST;
        last.opening.as_deref() != Some(opening)
            || sending.iter().any(new)
            || (at_newest && !last.hold)
    }

    /// This frame is laid out and not yet placed: scrolls it to where the reader stands.
    fn settle(
        &self,
        opening: &str,
        sending: &[String],
        frame: Bounds<Pixels>,
        window: &mut Window,
    ) {
        let rows: Vec<Row> = self
            .0
            .rows
            .take()
            .into_iter()
            .map(|(message_id, layout)| {
                let bounds = window.layout_bounds(layout);
                Row {
                    message_id,
                    top: bounds.top() - frame.top(),
                    bottom: bounds.bottom() - frame.top(),
                }
            })
            .collect();
        let handle = &self.0.handle;
        let show = self.0.last.borrow_mut().show.take();
        let linked = show.and_then(|id| rows.iter().find(|row| row.message_id == id));
        if let Some(linked) = linked {
            handle.set_offset(point(handle.offset().x, ABOVE_LINKED - linked.top));
        } else if self.shows_newest(opening, sending) {
            handle.scroll_to_bottom();
        } else {
            let offset = handle.offset();
            let kept = kept_offset(&self.0.last.borrow().rows, offset.y, &rows);
            handle.set_offset(point(offset.x, kept.unwrap_or(offset.y)));
        }
        self.0.last.replace(LastFrame {
            opening: Some(opening.to_owned()),
            rows,
            hold: false,
            show: None,
        });
    }
}

/// A message row that tells the scroll its layout.
struct StreamRow {
    message_id: String,
    row: AnyElement,
    scroll: StreamScroll,
}

/// The scrolling frame around the rows.
struct StreamFrame {
    opening: String,
    sending: Vec<String>,
    frame: AnyElement,
    scroll: StreamScroll,
}

impl IntoElement for StreamRow {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for StreamRow {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let layout = self.row.request_layout(window, cx);
        let message_id = std::mem::take(&mut self.message_id);
        self.scroll.0.rows.borrow_mut().push((message_id, layout));
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.row.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.row.paint(window, cx);
    }
}

impl IntoElement for StreamFrame {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for StreamFrame {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.scroll.0.rows.borrow_mut().clear();
        (self.frame.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.scroll
            .settle(&self.opening, &self.sending, bounds, window);
        self.frame.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.frame.paint(window, cx);
    }
}
