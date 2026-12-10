# 06: Month multi-day bars and «+N more»

**What to build:** In the month view, multi-day events are bars that wrap at the end of a week and continue on the next row. For a given cell height the geometry decides how many items fit; the rest becomes «+N more». Clicking «+N more» opens that day in the day view through `HubController` calls, not by setting shell state directly. See [spec](../spec.md).

**Blocked by:** 05

**Touches:** `crates/xbabel-app/src/surface/calendar_month.rs`, `crates/xbabel-app/src/surface/tests/`, `crates/xbabel-app/src/ui_calendar/grids.rs`, `crates/xbabel-app/src/controller/` (calendar navigation), `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] Surface tests: an event from Friday to Tuesday gives two bar segments on two week rows; a cell that fits three items with five events shows two items and «+3 more».
- [ ] Hub-seam test: the controller call behind «+N more» sets the view to day and the anchor date to the clicked day.
- [ ] The «+N more» control in `ui_calendar/grids.rs` calls that controller method; `main.rs` wires the click.
