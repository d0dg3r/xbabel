# 11: The calendar fetch reads zoned times in their zone

**What to build:** `parse_ics_events` (`crates/xbabel-calendar/src/ics.rs`, `parse_ics_datetime`) ignores `TZID` and reads every local time as UTC. An iCloud event at 14:00 `Europe/Zurich` shows at 15:00 in the **Hub** in winter (16:00 in summer), and so does every **Invitation** written by [06](06-new-invitations-into-the-invitation-calendar.md), since Teams sends `TZID=W. Europe Standard Time`. Use the resolver [10](10-invitation-times-zones-and-series.md) added (`crates/xbabel-calendar/src/ics/zone.rs`: IANA name, Windows→IANA table, then the text's `VTIMEZONE`) for every CalDAV and ICS fetch. See [spec](../spec.md).

**Blocked by:** 10

**Touches:** `crates/xbabel-calendar/src/ics.rs`, `crates/xbabel-calendar/src/ics/zone.rs`

**Status:** done

- [x] `xbabel-calendar` `parse_ics_events`: a VEVENT with `DTSTART;TZID=Europe/Zurich:20261214T140000` starts at 2026-12-14 13:00 UTC; with `TZID=W. Europe Standard Time` and its `VTIMEZONE`, the same.
- [x] `xbabel-calendar` `parse_ics_events`: a weekly `RRULE` series with a `TZID` start keeps its wall-clock time across the daylight-saving change (an occurrence in July starts at 12:00 UTC for 14:00 `Europe/Zurich`).
- [x] `xbabel-calendar` `parse_ics_events`: a `Z` time and a `VALUE=DATE` day read as before.

## Comments

- 2026-12-12: Found by the agent of 10; confirmed in `parse_ics_datetime`, which has no `TZID` branch. Floating times (no `TZID`, no `Z`) stay as they are unless the fix needs the local zone anyway; say what was chosen.

- 2026-12-12: Done on `ticket/account-calendars-11`.

  **Fetch path.** `parse_ics_events` reads the text's `VTIMEZONE`s once (`zone::vtimezones` over the whole object; both callers, CalDAV `calendar-data` and the ICS feed body, pass the whole `VCALENDAR`) and hands them to `expand_vevent`. A `DTSTART`/`DTEND` is read through `zone::WallClock`: the `TZID` as an IANA name, else the Windows table, else the text's own `VTIMEZONE` (same order and helpers as 10); a time no rule covers stays UTC.

  **Series.** `RRULE` expansion steps in the start's wall-clock time (`occurrence_start` now works on `NaiveDateTime`) and turns each occurrence into an instant through the start's `WallClock`, so a weekly 14:00 `Europe/Zurich` series is 13:00 UTC in winter and 12:00 UTC in summer. The occurrence id (`uid#epoch`) uses that instant. `ics/invitation.rs` `last_end` keeps its UTC stepping (it passes `naive_utc()` in).

  **Floating times** (no `TZID`, no `Z`) stay UTC in the fetch, as before. Reasons: the fix does not need the local zone; the **Invitation** reader's choice (`chrono::Local`) would make fetched times depend on the machine's `TZ` and every floating fixture with it; changing it is its own decision. `Z` and `VALUE=DATE` read as before.

  **Tests** (calendar `fetch_zoned_times`):
  - `a_fetched_iana_tzid_start_is_read_in_that_zone` (RED: 14:00 read as UTC)
  - `a_fetched_windows_tzid_start_with_its_vtimezone_is_read_in_that_zone` (green on arrival: the Windows table already resolves it after the first slice)
  - `a_fetched_zone_name_outside_the_table_is_read_by_the_rules_of_its_vtimezone` (RED: the fetch had no `VTIMEZONE`s; proves the whole text reaches the resolver)
  - `a_weekly_zoned_series_keeps_its_wall_clock_time_across_daylight_saving` (RED: July occurrence at 13:00 UTC)
  - `a_weekly_utc_series_keeps_its_utc_time_across_daylight_saving`, `a_weekly_all_day_series_keeps_its_dates` (guards for checkbox 3 on the new stepping; green on arrival). Single `Z` and `VALUE=DATE` values: `ics_and_rrule` `parses_timed_and_all_day_ics_events_with_line_unfolding_and_smart_join`, unchanged and green.

  **Changed expectations:** none; no existing test encoded the UTC misreading of a `TZID`.

  **Outside the Touches line:** `crates/xbabel-calendar/src/ics/invitation.rs` (two lines, the `occurrence_start` signature), `crates/xbabel-calendar/tests/fetch_zoned_times.rs` (new).

  **Open.** `RRULE` `UNTIL` is still read as UTC (RFC 5545 asks for UTC there when `DTSTART` has a `TZID`, so only a non-conforming floating `UNTIL` is off). `BYDAY`/`BYMONTHDAY` are still not expanded. `invitation_has_ended` with `COUNT` steps in UTC, so a zoned series crossing from summer to winter time can count as ended up to an hour early.
