# 05: Month geometry and base grid

**What to build:** A pure month geometry module on the surface seam: the weeks a month touches (4 to 6), Monday as first weekday, ISO week numbers. The month view draws 4–6 rows of equal height that fill the available height, a weekday header, an ISO week number column on the left, and cell content aligned to the top. This fixes months with six weeks losing their last week to the fixed five rows. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/surface/calendar_month.rs` (new), `crates/xbabel-app/src/surface/mod.rs`, `crates/xbabel-app/src/surface/tests/`, `crates/xbabel-app/src/ui_calendar/grids.rs`

**Status:** ready-for-agent

- [ ] Surface tests: February 2027 gives 4 weeks, March 2027 gives 5, August 2027 gives 6; ISO week numbers match across a year boundary (week 53 of 2026, week 1 of 2027).
- [ ] `render_month_grid` in `ui_calendar/grids.rs` draws the rows from the module instead of `(0..5)`, with weekday header and week number column.
- [ ] Cell content is aligned to the top of the cell.
