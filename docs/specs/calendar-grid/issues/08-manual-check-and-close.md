# 08: Manual check with real calendars and close

**What to build:** The owner checks the calendar grid against real **CalendarSource**s, then the spec is closed and FEATURES.md updated. See [spec](../spec.md).

**Blocked by:** 01, 02, 03, 04, 05, 06, 07

**Touches:** `docs/specs/calendar-grid/spec.md`, `docs/FEATURES.md`

**Status:** ready-for-human

- [ ] **Manual:** an all-day event, a multi-day event, an event after 22:00 and a month with six weeks look right in day, week and month. Noted under `## Comments` with date.
- [ ] **Manual:** text size changed in Settings scales the hour height; the grid opens at the expected hour.
- [ ] Spec status closed, FEATURES.md updated.

## Comments

- 2026-12-11 (agent, spec close): Tickets 01–07 are done on `feat/public-launch`, including the pixel-height one-line card rule (01 follow-up) and the review fixes (the opening follows the settled viewport; `surface/calendar_span.rs` shared by the all-day row and the month). `docs/FEATURES.md` and the README status block list the calendar grid as shipped. The two **Manual** boxes stay open for the owner, and with them the third box: the spec moves to `ready-for-human`, not `done`, until this ticket is `done`. Status stays `ready-for-human`.
- 2026-12-11 (agent): Two questions for the owner, both kept as they behave today, each with a `needs-triage` ticket:
  - **(a) Left-column toggle reaches beyond the calendar** ([09](09-left-column-toggle-scope.md)). Hiding a **CalendarSource** in the left column (ticket 07) removes it from `visible_events`, so that source's events also leave **Today**, the Command Palette and the **Call** Cockpit calendar widget, not only the four calendar views. Is that wanted, or should the toggle filter the calendar views only?
  - **(b) A full month day hides a multi-day bar everywhere** ([10](10-month-bar-on-a-full-day.md)). In the month view a bar shows only where every day it spans has room. If one of those days is full, the bar disappears on every day it spans and counts in «+N more» on each of them, also on days that had room. Is that wanted, or should the bar show in pieces on the days with room?
