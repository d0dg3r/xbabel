# 10: Invitation times with zones, series and all-day events

**What to build:** Read an **Invitation**'s times the way its iCalendar text means them. Ticket [06](06-new-invitations-into-the-invitation-calendar.md) reads `DTSTART`/`DTEND` with a `TZID` as UTC, so the «event has ended» check and the times sent to a Google **InvitationCalendar** are off by the zone's offset. Teams invitations always carry a `TZID` (for example `W. Europe Standard Time` with a `VTIMEZONE` block). A recurring series counts as ended after its first occurrence, and an all-day event reaches Google as a timed event. The CalDAV path writes the raw text and is not affected in the calendar itself. See [spec](../spec.md).

**Blocked by:** 06

**Touches:** `crates/xbabel-calendar/src/ics.rs`, `crates/xbabel-calendar/src/invitation_write.rs`, `crates/xbabel-calendar/src/google.rs`

**Status:** ready-for-agent

- [ ] `xbabel-calendar` `parse_invitation`: a `DTSTART;TZID=W. Europe Standard Time:20261211T230000` with its `VTIMEZONE` gives the start 2026-12-11 22:00 UTC; an IANA `TZID` (`Europe/Zurich`) gives the same; a floating time is read in the local zone.
- [ ] `xbabel-calendar`: an **Invitation** with an `RRULE` whose later occurrences are still ahead does not count as ended.
- [ ] `xbabel-calendar` Google import: an all-day **Invitation** (`DTSTART;VALUE=DATE`) is imported with `start.date`/`end.date`, and a timed one carries its `timeZone`.

## Comments

- 2026-12-12: Cut from the known gaps of 06. Check first whether `parse_ics_events` already resolves `TZID` for calendar fetches; reuse that instead of a second resolver.
