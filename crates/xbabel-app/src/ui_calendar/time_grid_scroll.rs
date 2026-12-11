//! Vertical scroll of the time grid, one per view, for the running session.
//! The Hub decides when the grid reopens (`HubController::time_grid_opening`); this file only
//! keeps the scroll handle and scrolls it to the opening offset when that value is new.
//! The month view does not scroll; it keeps the height its week rows got here, so the
//! month layout knows how many items fit a cell.

use super::*;
use std::cell::Cell;
use std::rc::Rc;

/// One scroll per time-grid view. Day and week keep their own position.
#[derive(Default)]
pub(crate) struct TimeGridScrolls {
    day: TimeGridScroll,
    week: TimeGridScroll,
    /// Height of the month's week rows at the last layout; 0 before the first one.
    month_rows_px: Rc<Cell<f32>>,
}

impl TimeGridScrolls {
    /// The scroll of the view's time grid; Day has its own, every other view uses the week's.
    pub(crate) fn of(&self, view: CalendarView) -> &TimeGridScroll {
        match view {
            CalendarView::Day => &self.day,
            _ => &self.week,
        }
    }

    /// The month rows' height, shared with the canvas in the month view that measures it.
    pub(crate) fn month_rows_px(&self) -> Rc<Cell<f32>> {
        self.month_rows_px.clone()
    }
}

/// Render only borrows the view, so the bookkeeping sits in cells.
pub(crate) struct TimeGridScroll {
    pub(crate) handle: ScrollHandle,
    /// The opening, viewport height and offset this scroll last went to.
    opened: Cell<Option<surface::TimeGridOpened>>,
    waiting_for_layout: Cell<bool>,
}

impl Default for TimeGridScroll {
    fn default() -> Self {
        Self {
            handle: ScrollHandle::new(),
            opened: Cell::new(None),
            waiting_for_layout: Cell::new(false),
        }
    }
}

impl TimeGridScroll {
    /// Scrolls to the opening offset once per new opening; paging keeps the opening, so the
    /// position stays. The viewport height is known only after the first layout, so the
    /// first frame asks for one more render. While the window settles (or resizes) and nobody
    /// scrolled, the scroll follows the opening offset of the new height.
    pub(crate) fn open(
        &self,
        opening: u64,
        viewport_px: f32,
        opening_offset_px: f32,
        cx: &mut Context<XbabelHubView>,
    ) {
        if viewport_px <= 0.0 {
            if !self.waiting_for_layout.replace(true) {
                cx.notify();
            }
            return;
        }
        self.waiting_for_layout.set(false);
        let frame = surface::TimeGridScrollFrame {
            opening,
            viewport_px,
            opening_offset_px,
            scrolled_px: -f32::from(self.handle.offset().y),
            max_scroll_px: f32::from(self.handle.max_offset().y),
        };
        let Some(next) = surface::time_grid_scroll_to(self.opened.get(), &frame) else {
            return;
        };
        self.handle.set_offset(point(px(0.), px(-next.offset_px)));
        self.opened.set(Some(next));
    }
}
