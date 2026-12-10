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
    /// The Hub's time grid opening this scroll last went to the opening offset for.
    opened_for: Cell<Option<u64>>,
    waiting_for_layout: Cell<bool>,
}

impl Default for TimeGridScroll {
    fn default() -> Self {
        Self {
            handle: ScrollHandle::new(),
            opened_for: Cell::new(None),
            waiting_for_layout: Cell::new(false),
        }
    }
}

impl TimeGridScroll {
    /// Scrolls to the opening offset once per new opening; paging keeps the opening, so the
    /// position stays. The viewport height is known only after the first layout, so the
    /// first frame asks for one more render.
    pub(crate) fn open(
        &self,
        opening: u64,
        viewport_px: f32,
        opening_offset_px: f32,
        cx: &mut Context<XbabelHubView>,
    ) {
        if self.opened_for.get() == Some(opening) {
            return;
        }
        if viewport_px <= 0.0 {
            if !self.waiting_for_layout.replace(true) {
                cx.notify();
            }
            return;
        }
        self.handle
            .set_offset(point(px(0.), px(-opening_offset_px)));
        self.opened_for.set(Some(opening));
        self.waiting_for_layout.set(false);
    }
}
