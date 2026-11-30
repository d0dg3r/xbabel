# 03: All 4 Calendar Views, Overlap Columns & Event Editor

**What to build:** Upgrade the central calendar surface to support Day, Week (default), Month, and Agenda views (`1`–`4`), side-by-side overlap columns with inspector conflict indicators, RSVP controls, and a Create/Edit Event dialog with default-calendar-per-**Context** routing, optional extra target calendars, simple recurrences, and Jitsi/Custom meeting-link generation.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Day, Week (default), Month, and Agenda views render **`UnifiedEvent`**s accurately in local time and switch cleanly via toolbar and keyboard shortcuts `1`–`4`.
- [ ] Overlapping timed events lay out side-by-side in non-overlapping columns and surface a conflict notice in the right inspector panel.
- [ ] Event editor creates/edits events (including single recurring instances and simple Daily/Weekly/Monthly repeat rules), routes writes to the active **Context**'s default writable **`CalendarSource`** (with optional extra target calendars), and prevents editing read-only ICS sources.
- [ ] Meeting-link dropdown generates Jitsi room URLs on the configured domain or accepts a custom meeting URL.
