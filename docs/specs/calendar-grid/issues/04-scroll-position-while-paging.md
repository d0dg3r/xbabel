# 04: Scroll position kept while paging

**What to build:** The vertical scroll position of the time grid is kept per view for the session. Paging with ‹ › keeps it; switching the view or pressing «Today» resets it to the opening offset from ticket 01. Nothing is persisted. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/ui_calendar/week.rs`, `crates/xbabel-app/src/main.rs`

**Status:** done

- [x] Paging forward and back in `ui_calendar/week.rs` keeps the vertical offset; the scroll handle lives in the shell state in `main.rs`, one per view.
- [x] Switching day ↔ week or pressing «Today» resets the offset to the opening offset.
- [x] Nothing about the scroll position is written to the store.

## Comments

- 2026-12-10 (implementer): `HubController::time_grid_opening()` (session-only counter in `controller/calendar.rs`) decides keep/reset: `step_period` leaves it, `set_calendar_view` to another view and `jump_today` start a new opening. Hub tests in `controller/tests/calendar.rs` (`paging_keeps_the_time_grid_where_it_was_scrolled`, `switching_between_day_and_week_reopens_the_time_grid`, `today_reopens_the_time_grid_even_on_the_shown_week`, `a_restarted_hub_opens_the_time_grid_fresh`; the last one is a lock and was green on first run). The `thread_local` in `ui_calendar/week.rs` is gone; the shell field `time_grid_scrolls: ui_calendar::TimeGridScrolls` in `main.rs` holds one scroll handle each for day and week (`ui_calendar/time_grid_scroll.rs`) and scrolls to the opening offset when the Hub's opening is new. main.rs stays net-negative: `calendar_action_control` moved to `ui_calendar/center.rs` (ceiling 2018 → 1988). Palette jumps to an event (anchor set directly) keep the scroll; not in this ticket's rule. Not checked by eye in the running app.
