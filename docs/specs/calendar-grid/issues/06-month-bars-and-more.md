# 06: Month multi-day bars and «+N more»

**What to build:** In the month view, multi-day events are bars that wrap at the end of a week and continue on the next row. For a given cell height the geometry decides how many items fit; the rest becomes «+N more». Clicking «+N more» opens that day in the day view through `HubController` calls, not by setting shell state directly. See [spec](../spec.md).

**Blocked by:** 05

**Touches:** `crates/xbabel-app/src/surface/calendar_month.rs`, `crates/xbabel-app/src/surface/tests/`, `crates/xbabel-app/src/ui_calendar/grids.rs`, `crates/xbabel-app/src/controller/` (calendar navigation), `crates/xbabel-app/src/main.rs`

**Status:** done

- [x] Surface tests: an event from Friday to Tuesday gives two bar segments on two week rows; a cell that fits three items with five events shows two items and «+3 more».
- [x] Hub-seam test: the controller call behind «+N more» sets the view to day and the anchor date to the clicked day.
- [x] The «+N more» control in `ui_calendar/grids.rs` calls that controller method; `main.rs` wires the click.

## Comments

- 2026-12-10 (implementer): `surface::month_layout(&MonthLayoutInput { anchor, events, zone, cell_height_px, text_factor })` in `surface/calendar_month.rs` packs each week row like the all-day row of ticket 03: items (`MonthItem` with first/last day column and slot row; one-day events are one-column chips) and `more_per_day`. `month_cell_slots` turns the cell height into item slots (`MONTH_CELL_HEADER_PX`, `MONTH_ITEM_STEP_PX`, scaled by the text size factor). A day with more items than slots gives its last slot to «+N more»; a bar shows only where every day it covers has room, otherwise it counts in each of those days. Events are placed by their days in the Hub zone (a timed event ending at local midnight does not touch the next day). Surface tests `an_event_from_friday_to_tuesday_wraps_into_two_bar_segments_on_two_week_rows`, `a_cell_that_fits_three_items_with_five_events_shows_two_and_three_more`. Hub: `HubController::open_day_from_month(date)` = `set_anchor_date` + `set_calendar_view(Day)` (so the time grid opens fresh); test `more_in_a_month_cell_opens_that_day_in_the_day_view`; `set_anchor_date` lost its `allow(dead_code)`. Copy `calendar_month_more(n)` («+N weitere» / «+N more») in `interface_language/copy_calendar.rs`. `render_month_grid` in `ui_calendar/grids.rs` takes `visible_events()` (adjacent-month days in the first/last row now show their events too) and draws cells as backgrounds with absolutely placed bars/chips; the «+N more» control's click listener lives there and calls `open_day_from_month`, so `main.rs` did not change (frozen). The rows' height comes from a `canvas` probe that stores it in `TimeGridScrolls::month_rows_px()` and refreshes the window when it changes; the very first frame lays out with height 0 (everything «+N more») for one frame. `event_falls_on_day` in `ui_calendar/mod.rs` had no caller left and is gone. Shell scans in `controller/tests/calendar_month_shell.rs`. Not checked by eye in the running app.
