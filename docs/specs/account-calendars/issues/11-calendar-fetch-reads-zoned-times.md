# 11: The calendar fetch reads zoned times in their zone

**What to build:** `parse_ics_events` (`crates/xbabel-calendar/src/ics.rs`, `parse_ics_datetime`) ignores `TZID` and reads every local time as UTC. An iCloud event at 14:00 `Europe/Zurich` shows at 15:00 in the **Hub** in winter (16:00 in summer), and so does every **Invitation** written by [06](06-new-invitations-into-the-invitation-calendar.md), since Teams sends `TZID=W. Europe Standard Time`. Use the resolver [10](10-invitation-times-zones-and-series.md) added (`crates/xbabel-calendar/src/ics/zone.rs`: IANA name, Windows→IANA table, then the text's `VTIMEZONE`) for every CalDAV and ICS fetch. See [spec](../spec.md).

**Blocked by:** 10

**Touches:** `crates/xbabel-calendar/src/ics.rs`, `crates/xbabel-calendar/src/ics/zone.rs`

**Status:** ready-for-agent

- [ ] `xbabel-calendar` `parse_ics_events`: a VEVENT with `DTSTART;TZID=Europe/Zurich:20261214T140000` starts at 2026-12-14 13:00 UTC; with `TZID=W. Europe Standard Time` and its `VTIMEZONE`, the same.
- [ ] `xbabel-calendar` `parse_ics_events`: a weekly `RRULE` series with a `TZID` start keeps its wall-clock time across the daylight-saving change (an occurrence in July starts at 12:00 UTC for 14:00 `Europe/Zurich`).
- [ ] `xbabel-calendar` `parse_ics_events`: a `Z` time and a `VALUE=DATE` day read as before.

## Comments

- 2026-12-12: Found by the agent of 10; confirmed in `parse_ics_datetime`, which has no `TZID` branch. Floating times (no `TZID`, no `Z`) stay as they are unless the fix needs the local zone anyway; say what was chosen.
