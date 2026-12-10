# 01: Time-grid geometry and the week over 24 hours

**What to build:** A pure geometry module on the surface seam that turns a day's events into positioned blocks of the time grid. It maps minutes to y at 48 px per hour times the Hub text size factor, gives every event at least 15 minutes of height, splits an event that crosses midnight into parts that keep the **UnifiedEvent** id, shows 24 hours of wall-clock time on daylight-saving days, and computes the opening scroll offset (07:00, 30 minutes before an earlier event in view, or «now» in the upper third when today is in view). All of it takes the Hub's time zone and clock as input: no `Local::now`. The week view then draws 00–24 from this module instead of its fixed 07–22 window; cards shorter than 30 minutes show time and title on one line. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/surface/calendar_time_grid.rs` (new), `crates/xbabel-app/src/surface/mod.rs`, `crates/xbabel-app/src/surface/tests/`, `crates/xbabel-app/src/ui_calendar/week.rs`

**Status:** ready-for-agent

- [ ] Surface tests: minute → y at text size factors 1.0 and 1.25; an event of 5 minutes gets 15 minutes of height.
- [ ] Surface tests: an event from 23:00 to 01:00 gives two parts on two days with the same **UnifiedEvent** id.
- [ ] Surface tests: on the spring and autumn daylight-saving days in Europe/Zurich, a 09:00 event sits at the same y as on a normal day and the grid still has 24 hour rows.
- [ ] Surface tests: opening offset is 07:00 with no early event, 30 minutes before a 05:00 event, and puts «now» in the upper third when today is in view.
- [ ] `ui_calendar/week.rs` draws 00–24 from the new module, scrolls inside itself, and reads no wall clock (`controller-wall-clock` guardrail stays green).
- [ ] A card under 30 minutes renders time and title on one line in `ui_calendar/week.rs`.
