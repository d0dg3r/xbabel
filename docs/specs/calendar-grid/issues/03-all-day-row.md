# 03: All-day row with multi-day bars

**What to build:** Above the time grid in day and week sits an all-day row. Events marked all-day and events of 24 hours or more are bars across the days they cover; they never appear inside the hour grid. The row shows at most three rows of bars, then a «+N» marker per day. The row stays put while the time grid scrolls vertically; header, all-day row and time grid scroll together horizontally when the columns hit the ADR-0020 floor. The bar packing is pure geometry on the surface seam. See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/surface/calendar_time_grid.rs`, `crates/xbabel-app/src/surface/tests/`, `crates/xbabel-app/src/ui_calendar/week.rs`

**Status:** ready-for-agent

- [ ] Surface tests: a three-day event in a week packs to one bar spanning three columns; a fourth overlapping bar on a day yields «+1» for that day.
- [ ] Surface tests: an event of exactly 24 hours that is not flagged all-day goes to the all-day row, not the grid.
- [ ] `ui_calendar/week.rs` renders the all-day row outside the vertical scroll and inside the shared horizontal scroll, for day and week.
