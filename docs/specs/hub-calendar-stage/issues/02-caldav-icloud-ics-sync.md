# 02: CalDAV/iCloud & ICS Feed Sync with Accounts Onboarding Dialog

**What to build:** Connect CalDAV (Apple iCloud, Nextcloud, Custom CalDAV with `.well-known/caldav` autodiscovery) and read-only ICS feeds end-to-end, including a graphical Accounts dialog to configure **Account**s, toggle/color **`CalendarSource`**s, run a 5-minute background sync (-30 to +90 days) with RRULE expansion, and write/RSVP CalDAV events.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Graphical Accounts dialog supports presets for Apple iCloud (with app-specific password guidance), Nextcloud, Custom CalDAV, and ICS feeds, storing credentials in `SecretStore`.
- [ ] Discovered **`CalendarSource`**s can be individually enabled/disabled, color-coded, and marked read-only (for ICS) vs writable (for CalDAV).
- [ ] Sync engine fetches events across -30 to +90 days on a 5-minute timer and manual refresh, expands `RRULE` recurrences, preserves UTC timed events and `NaiveDate` all-day events, and merges into SQLite as **`UnifiedEvent`**s.
- [ ] CalDAV connector supports creating, updating, and RSVPing events against loopback/test CalDAV servers and surfaces sync errors cleanly without losing optimistic local feedback.
