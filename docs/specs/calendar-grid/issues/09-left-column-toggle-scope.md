# 09: Does the left-column source toggle hide events outside the calendar?

**What to build:** Nothing yet; this is a question for the owner. Today a **CalendarSource** hidden in the calendar's left column (ticket 07, `HubController::toggle_calendar_source_shown`) leaves `visible_events`. Everything that reads `visible_events` drops that source's events: the four calendar views, and also **Today**, the Command Palette and the **Call** Cockpit calendar widget. The **Settings** `enabled` flag is untouched and nothing is saved. The owner decides whether the toggle should filter only the calendar views, or keep today's behaviour. If it changes, the ticket gets a Hub-seam checkbox per surface. See [spec](../spec.md) and [08](08-manual-check-and-close.md).

**Blocked by:** none

**Touches:** `crates/xbabel-app/src/controller/calendar.rs`, `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/controller/palette.rs`, `crates/xbabel-app/src/controller/call_cockpit.rs` (only if the behaviour changes)

**Status:** ready-for-agent

- [x] The owner decides: calendar views only, or every surface (current behaviour). Noted under `## Comments` with date.
- [ ] **Hub**: a **CalendarSource** hidden in the left column leaves the four calendar views.
- [ ] **Hub**: its **UnifiedEvent**s stay on **Today** (agenda and interrupt band).
- [ ] **Hub**: they stay in the **Command Palette**.
- [ ] **Hub**: they stay in the calendar widget of the **Call** Cockpit.
- [ ] **Hub**: a source switched off in **Settings** stays away everywhere, as before.

## Comments

- 2026-12-11 (agent): Raised at the close of tickets 01–07. Current behaviour kept until the owner decides.
- 2026-12-31 (owner): calendar views only.
