# 03: All-day row with multi-day bars

**What to build:** Above the time grid in day and week sits an all-day row. Events marked all-day and events of 24 hours or more are bars across the days they cover; they never appear inside the hour grid. The row shows at most three rows of bars, then a «+N» marker per day. The row stays put while the time grid scrolls vertically; header, all-day row and time grid scroll together horizontally when the columns hit the ADR-0020 floor. The bar packing is pure geometry on the surface seam. See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/surface/calendar_time_grid.rs`, `crates/xbabel-app/src/surface/tests/`, `crates/xbabel-app/src/ui_calendar/week.rs`

**Status:** done

- [x] Surface tests: a three-day event in a week packs to one bar spanning three columns; a fourth overlapping bar on a day yields «+1» for that day.
- [x] Surface tests: an event of exactly 24 hours that is not flagged all-day goes to the all-day row, not the grid.
- [x] `ui_calendar/week.rs` renders the all-day row outside the vertical scroll and inside the shared horizontal scroll, for day and week.

## Comments

- 2026-12-10 (implementer): `surface::time_grid` now returns `all_day: AllDayRow` (`bars` with first/last day column and slot row, `more_per_day` per column; `TIME_GRID_ALL_DAY_MAX_ROWS = 3`). Flagged all-day events and timed events of 24 hours or more leave `parts`; a long timed event ending at local midnight does not touch the next day. `render_time_grid` in `ui_calendar/week.rs` draws the row between header and the vertical scroll, and wraps header, all-day row and hours in one `overflow_x_scroll` with `min_w` = time column + `calendar_grid_column_min_w()` per day. The old per-track all-day chips (`wk-allday`) are gone. Bars are clipped to the days in view; no arrows for a bar that continues outside the range. Not checked by eye in the running app.
