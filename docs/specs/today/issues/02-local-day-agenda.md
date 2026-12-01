# 02: Local-day agenda

**What to build:** On **Today**, the agenda lists every **UnifiedEvent** of the local calendar day in the active **Context**. All-day entries come first, ordered by title. Timed entries follow by start time, and equal start times by title. Past events stay on the list. An empty day stays visible as «Der Tag ist frei». Each row shows the time span or «ganztägig», the title, and the color of the first **CalendarSource** on that **UnifiedEvent**. Passing a `now` after local midnight rolls the agenda to the new day.

**Blocked by:** 01: Today is the landing section

**Status:** ready-for-agent

- [ ] The agenda contains only **UnifiedEvent**s on the local day of `now`, filtered by **Context**.
- [ ] Order is all-day by title, then timed by start, ties by title.
- [ ] Events that already ended stay on the agenda.
- [ ] An empty day is reported as empty so the shell can show «Der Tag ist frei».
- [ ] Each row exposes time-or-«ganztägig», title, and the first **CalendarSource** color.
- [ ] A later `now` on the next local date replaces the agenda with that date.
