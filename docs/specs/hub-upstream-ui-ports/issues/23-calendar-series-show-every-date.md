# 23: A calendar series shows every date

**What to build:** A repeating event of an ICS or CalDAV **CalendarSource** appears on every date its rule names, however long the series runs. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-calendar/src/ics.rs`, `crates/xbabel-calendar/tests/ics_and_rrule.rs`

**Status:** ready-for-agent

**Upstream:** `16336b87` (all-day series with an end date); the rest is our own finding

- [ ] `xbabel-calendar`: a daily series that started more than 400 days before the sync window appears in the window. Today `expand_occurrences` stops after 400 steps from the first date.
- [ ] `xbabel-calendar`: a weekly rule with `BYDAY=MO,WE,FR` appears on all three days. Today `BYDAY` is ignored.
- [ ] `xbabel-calendar`: a yearly rule appears every year. Today only its first date does.
- [ ] `xbabel-calendar`: a monthly rule on a weekday (`BYDAY=2TU`, `BYDAY=-1FR`) or on a day (`BYMONTHDAY`) appears on the right date; a month without that date has none.
- [ ] `xbabel-calendar`: an all-day series with a date-only `UNTIL` keeps its last day.
- [ ] `xbabel-calendar`: a rule with parts we do not support keeps the dates we can name and says so in a **DiagnosticEvent**, without the title of the event.
- [ ] The work for one event has a limit that does not depend on how old the series is.

## Comments

- Found while reading the wave on 2026-12-31. Outlook and Google expand their series on the server and are not affected.
