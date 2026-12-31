# 37: Cancelled and moved dates of a series

**What to build:** A date that was taken out of a series in an ICS or CalDAV **CalendarSource** does not appear, and a moved one appears only at its new time. See [spec](../spec.md).

**Blocked by:** 23 A calendar series shows every date (same reader)

**Touches:** `crates/xbabel-calendar/src/ics.rs`, `crates/xbabel-calendar/src/ics/recurrence.rs`

**Status:** ready-for-agent

**Upstream:** None. Found while working on ticket 23.

- [ ] `xbabel-calendar`: a date named by `EXDATE` does not appear, as an instant, as a local time with `TZID` and as a day.
- [ ] `xbabel-calendar`: an event with `RECURRENCE-ID` takes the place of that date of its series, also when it stands before the series in the text.
- [ ] `xbabel-calendar`: an event with `RECURRENCE-ID` and `STATUS:CANCELLED` takes the date away.
- [ ] `xbabel-calendar`: a date named by `RDATE` appears in addition.
