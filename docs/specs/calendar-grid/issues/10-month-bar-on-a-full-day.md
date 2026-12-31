# 10: Should a multi-day bar in the month view vanish because one of its days is full?

**What to build:** Nothing yet; this is a question for the owner. Today `surface::month_layout` (ticket 06, `surface/calendar_month.rs`) shows a multi-day bar only where every day it spans has a free slot. When one of those days is full, the bar is hidden on every day it spans and counts in «+N more» on each of them, also on the days that had room. The owner decides whether that stays, or whether the bar should show in pieces on the days with room and count in «+N more» only on the full day. If it changes, the ticket gets a surface test for both cases. See [spec](../spec.md) and [08](08-manual-check-and-close.md).

**Blocked by:** none

**Touches:** `crates/xbabel-app/src/surface/calendar_month.rs`, `crates/xbabel-app/src/surface/tests/`, `crates/xbabel-app/src/ui_calendar/grids.rs` (only if the behaviour changes)

**Status:** ready-for-agent

- [x] The owner decides: hide the whole bar (current behaviour), or show it in pieces on the days with room. Noted under `## Comments` with date.
- [ ] Surface test: a multi-day bar shows on the days with room and counts in «+N more» only on the full day.
- [ ] Surface test: a bar with room on every day stays one piece.

## Comments

- 2026-12-11 (agent): Raised at the close of tickets 01–07. Current behaviour kept until the owner decides.
- 2026-12-31 (owner): show the bar in pieces on the days with room.
