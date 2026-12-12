# 10: Invitation times with zones, series and all-day events

**What to build:** Read an **Invitation**'s times the way its iCalendar text means them. Ticket [06](06-new-invitations-into-the-invitation-calendar.md) reads `DTSTART`/`DTEND` with a `TZID` as UTC, so the «event has ended» check and the times sent to a Google **InvitationCalendar** are off by the zone's offset. Teams invitations always carry a `TZID` (for example `W. Europe Standard Time` with a `VTIMEZONE` block). A recurring series counts as ended after its first occurrence, and an all-day event reaches Google as a timed event. The CalDAV path writes the raw text and is not affected in the calendar itself. See [spec](../spec.md).

**Blocked by:** 06

**Touches:** `crates/xbabel-calendar/src/ics.rs`, `crates/xbabel-calendar/src/invitation_write.rs`, `crates/xbabel-calendar/src/google.rs`

**Status:** done

- [x] `xbabel-calendar` `parse_invitation`: a `DTSTART;TZID=W. Europe Standard Time:20261211T230000` with its `VTIMEZONE` gives the start 2026-12-11 22:00 UTC; an IANA `TZID` (`Europe/Zurich`) gives the same; a floating time is read in the local zone.
- [x] `xbabel-calendar`: an **Invitation** with an `RRULE` whose later occurrences are still ahead does not count as ended.
- [x] `xbabel-calendar` Google import: an all-day **Invitation** (`DTSTART;VALUE=DATE`) is imported with `start.date`/`end.date`, and a timed one carries its `timeZone`.

## Comments

- 2026-12-12: Cut from the known gaps of 06. Check first whether `parse_ics_events` already resolves `TZID` for calendar fetches; reuse that instead of a second resolver.

- 2026-12-12: Done on `ticket/account-calendars-10`.

  **Resolver.** `parse_ics_events` (the calendar fetch path) did not resolve `TZID`: it read every local time as UTC, so there was nothing to reuse. The new resolver lives in `crates/xbabel-calendar/src/ics/zone.rs`, beside `ics.rs`, so the fetch path can take it later. Order: the `TZID` as an IANA name (`chrono-tz`); else a Windows zone name through a small table of the common zones (CLDR `windowsZones.xml`, territory `001`; `W. Europe Standard Time` is `Europe/Berlin`); else the text's own `VTIMEZONE` with that `TZID`, by the `TZOFFSETTO` of the `STANDARD`/`DAYLIGHT` observance whose onset (`DTSTART`, yearly `BYMONTH` + `BYDAY` such as `-1SU`) came last. `Z` and `VALUE=DATE` read as before. A floating time is read in this machine's local zone (`chrono::Local`); the scan has no **Hub** zone at hand. A wall-clock time that occurs twice is its first instant; one the spring change skips falls back to UTC. Why IANA first and a table rather than only the `VTIMEZONE`: the IANA zone knows every year's rules (the `VTIMEZONE` only the rules Microsoft sent) and gives Google its `timeZone`. Why not `chatsvc::ical::resolve_tzid` (same idea in the vendored Teams engine): `xbabel-calendar` would then pull the whole Teams engine (session, websockets); its table also has fewer zones.

  **Dependency.** `xbabel-calendar` now names `chrono-tz = "0.10"`. It was already in the build (`xbabel-app`, `chatsvc`); `Cargo.lock` only gains the edge.

  **Invitation fields** (`xbabel-core` `Invitation`): `last_end_epoch_secs` (end of the last occurrence; `None` for a series without `UNTIL`/`COUNT`), `all_day_date` / `all_day_end_date` (`YYYY-MM-DD`, as `UnifiedEvent`), `time_zone` (IANA name of `DTSTART`'s `TZID`; `None` for UTC, floating, all-day and `VTIMEZONE`-only zones).

  **Series.** `xbabel_calendar::ics::invitation_has_ended(&Invitation, now)` decides "ended": a single event by its end; an `RRULE` with `UNTIL` by `UNTIL` plus the event's length; with `COUNT` by the end of occurrence `COUNT` in whole `FREQ` steps (a `BYDAY` with several days ends sooner, so this never counts a series as ended too early); no `UNTIL`/`COUNT` never ends; a rule the reader does not expand (`FREQ=YEARLY`) never ends. `xbabel_mail::run_invitation_scans` now asks this instead of comparing `end_epoch_secs`.

  **Google.** `google_import_body` (import and update) sends `start.date`/`end.date` for an all-day **Invitation** and adds `timeZone` to `start`/`end` when the **Invitation** has one. A `Z` time keeps the bare `dateTime` (06's test unchanged).

  **Tests** (each RED first, then GREEN):
  - calendar `invitation_times`: `an_iana_tzid_is_read_in_that_zone`, `a_windows_tzid_with_its_vtimezone_is_read_in_that_zone`, `a_zone_name_outside_the_table_is_read_by_the_rules_of_its_vtimezone`
  - calendar `invitation_floating_time` (alone in its binary; sets `TZ=America/New_York`): `a_floating_time_is_read_in_the_local_zone`
  - calendar `invitation_series`: `a_series_whose_later_occurrences_are_ahead_has_not_ended`, `a_series_without_until_or_count_never_ends`, `a_series_whose_until_has_passed_has_ended`, `a_yearly_series_with_later_occurrences_ahead_has_not_ended`
  - calendar `invitation_write`: `a_google_all_day_invitation_is_imported_with_start_and_end_dates`, `a_google_timed_invitation_carries_its_time_zone`
  - app `controller::tests::invitations` (the scan wiring): `a_series_whose_later_occurrences_are_ahead_is_written`

  **Outside the Touches line.** `crates/xbabel-calendar/src/ics/zone.rs` (new), `ics/invitation.rs`, `crates/xbabel-core/src/domain.rs` (the four fields), `crates/xbabel-mail/src/invitations.rs` (the ended check), `crates/xbabel-app/src/controller/tests/invitations.rs` (one test), `crates/xbabel-calendar/Cargo.toml`, `Cargo.lock`. `google.rs` needed no change: the body is built in `invitation_write.rs`.

  **Open.** The calendar fetch path (`parse_ics_events`) still reads `TZID` times as UTC, so a written Teams event shows an hour off in the **Hub** after the next fetch of a CalDAV **InvitationCalendar** until it switches to `ics::zone` (small change, own ticket). `RRULE` `UNTIL` given as a floating or `TZID` time is read as UTC. A floating Google event gets no `timeZone`. All-day **Invitation** epochs stay UTC midnight.
