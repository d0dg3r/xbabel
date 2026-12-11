# 01: Time-grid geometry and the week over 24 hours

**What to build:** A pure geometry module on the surface seam that turns a day's events into positioned blocks of the time grid. It maps minutes to y at 48 px per hour times the Hub text size factor, gives every event at least 15 minutes of height, splits an event that crosses midnight into parts that keep the **UnifiedEvent** id, shows 24 hours of wall-clock time on daylight-saving days, and computes the opening scroll offset (07:00, 30 minutes before an earlier event in view, or «now» in the upper third when today is in view). All of it takes the Hub's time zone and clock as input: no `Local::now`. The week view then draws 00–24 from this module instead of its fixed 07–22 window; cards too low for two lines of text show time and title on one line. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/surface/calendar_time_grid.rs` (new), `crates/xbabel-app/src/surface/mod.rs`, `crates/xbabel-app/src/surface/tests/`, `crates/xbabel-app/src/ui_calendar/week.rs`

**Status:** done

- [x] Surface tests: minute → y at text size factors 1.0 and 1.25; an event of 5 minutes gets 15 minutes of height.
- [x] Surface tests: an event from 23:00 to 01:00 gives two parts on two days with the same **UnifiedEvent** id.
- [x] Surface tests: on the spring and autumn daylight-saving days in Europe/Zurich, a 09:00 event sits at the same y as on a normal day and the grid still has 24 hour rows.
- [x] Surface tests: opening offset is 07:00 with no early event, 30 minutes before a 05:00 event, and puts «now» in the upper third when today is in view.
- [x] `ui_calendar/week.rs` draws 00–24 from the new module, scrolls inside itself, and reads no wall clock (`controller-wall-clock` guardrail stays green).
- [x] A card too low for two lines (`time_grid_two_line_min_px`) renders time and title on one line in `ui_calendar/week.rs`.

## Comments

- 2026-12-10 (implementer): Follow-up from `docs/screenshots/calendar-week.png`: a 30-minute card is 24 px tall and could not hold two lines (Wed 13:30 showed only its time, «Dentist» drew its title over its time). The one-line rule is now pixel height, not minutes: `surface::time_grid_two_line_min_px(text_factor)` = (title line 16 px + time line 14 px) × factor + 2 × (padding 4 px + border 1 px), 40 px at 1.0 and 47.5 px at 1.25; `TimeGridPart::one_line` is `height_px` below that. The card text tokens (`TIME_GRID_CARD_*`) live in `surface/calendar_time_grid.rs`, and `ui_calendar/week.rs` draws with them, so text and line heights now scale with the **Hub** text size factor and match what the rule measures. Surface tests: `a_thirty_minute_part_is_too_short_for_two_lines_at_standard_size` (30 min one line, 60 min two lines at 1.0), `the_larger_hub_text_size_needs_a_taller_card_for_two_lines` (45 min one line, 50 min two lines at 1.25; checked against a mutant without factor scaling).
