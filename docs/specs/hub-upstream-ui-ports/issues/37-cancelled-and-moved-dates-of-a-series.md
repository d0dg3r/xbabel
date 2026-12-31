# 37: Cancelled and moved dates of a series

**What to build:** A date that was taken out of a series in an ICS or CalDAV **CalendarSource** does not appear, and a moved one appears only at its new time. See [spec](../spec.md).

**Blocked by:** 23 A calendar series shows every date (same reader)

**Touches:** `crates/xbabel-calendar/src/ics.rs`, `crates/xbabel-calendar/src/ics/recurrence.rs`

**Status:** done

**Upstream:** None. Found while working on ticket 23.

- [x] `xbabel-calendar`: a date named by `EXDATE` does not appear, as an instant, as a local time with `TZID` and as a day.
- [x] `xbabel-calendar`: an event with `RECURRENCE-ID` takes the place of that date of its series, also when it stands before the series in the text.
- [x] `xbabel-calendar`: an event with `RECURRENCE-ID` and `STATUS:CANCELLED` takes the date away.
- [x] `xbabel-calendar`: a date named by `RDATE` appears in addition.

## Comments

- 2026-12-31: `ics/exceptions.rs`. The whole text is read before the first series, so the order does not matter. A moved date keeps its place in the series, so an answer to it still names the right date.
- Not read: «this and all later dates» (`RANGE=THISANDFUTURE`). Calendars write a new series instead.
