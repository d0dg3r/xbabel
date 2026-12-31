# Feature Spec: Calendar Grid

**Status:** ready-for-human (tickets 01–07 done; only the owner's manual check in 08 remains; 10 is done; 09 was decided on 2026-12-31 and is ready-for-agent)

Takes over the calendar grid geometry that [obsidian-craft-pass-2](../obsidian-craft-pass-2/spec.md) left out of scope. Keeps the column floor of [hub-shell-layout](../hub-shell-layout/spec.md) ([ADR-0020](../../adr/0020-hub-shell-layout-geometry.md)). [readme-screenshots](../readme-screenshots/spec.md) waits for it, because its week picture shows this grid.

## Problem Statement

The calendar's three grid views look broken.

The week view draws only 07:00 to 22:00. Earlier and later events cannot be reached, and empty space sits under the grid. All-day events have no row of their own.

The day view is a second, separate renderer of fixed height. It squeezes 06:00 to 22:00 into 480 px, has no hour labels, caps events between 44 and 220 px whatever their length, and has no left column with the month and the **CalendarSource**s.

The month view always draws five week rows, so a month that touches six weeks loses its last week. Its cells shrink to their content and sit at uneven heights, and it has no weekday header.

The whole geometry lives in the drawing code with the local clock, so none of it is tested.

## Solution

Day and week share one time grid, with one column for the day and seven for the week. It covers the whole day from 00:00 to 24:00 and scrolls inside itself. It has an hour axis, an all-day row that stays put, overlap columns, and the now line. On open it starts at 07:00, or half an hour before an earlier event in view, or with the now line in its upper third on today. One hour is 48 px times the **Hub** text size factor. An event is as tall as it lasts, at least 15 minutes. Events that cross midnight are split. Events of 24 hours or more, and all-day events, go into the all-day row as bars across their days, at most three rows, then «+N».

The month view draws as many week rows as the month touches (four to six), all the same height and filling the view. It has a weekday header and an ISO week number column. Each cell's content sits at the top. Multi-day events are bars across their days in a week row and wrap at the row's end. Events that do not fit become «+N more», which opens that day in the day view.

The left column with the mini month and the **CalendarSource**s shows in the day, week, month and agenda views alike.

All of this geometry is computed by pure functions on the **Hub**'s surface seam from the **Hub**'s time zone and clock. The drawing code only draws what they return.

## User Stories

1. As a user, I want to scroll the week to an event at 06:30 or 22:30, so that early and late events are not lost.
2. As a user, I want the week grid to fill the view without empty space below it, so that the calendar looks finished.
3. As a user, I want the grid to open at 07:00, so that I see the working day first.
4. As a user, I want the grid to open half an hour before an earlier event in view, so that I do not miss it.
5. As a user, I want today's grid to open with the now line in its upper third, so that I see what comes next.
6. As a user, I want the day view to have the same hour axis as the week, so that I can read times in it.
7. As a user, I want the day view to look like one column of the week, so that switching views does not change how events look.
8. As a user, I want an event as tall as it lasts, so that a two-hour meeting looks twice as long as a one-hour one.
9. As a user, I want a 15-minute event to stay clickable and show its title on one line with its time, so that short events are readable.
10. As a user, I want overlapping events side by side, so that I see conflicts.
11. As a user, I want all-day events in a row above the grid that stays put while the grid scrolls, so that I always see them.
12. As a user, I want a multi-day event as one bar across its days, so that I see how long it runs.
13. As a user, I want at most three rows of all-day bars and «+N» for the rest, so that the grid keeps its room.
14. As a user, I want an event from 22:00 to 02:00 in both days, so that I see it in each.
15. As a user, I want both parts of a split event to open the same **UnifiedEvent**, so that it behaves as one event.
16. As a user, I want events on a daylight-saving day to sit at their local times, and events in the repeated hour side by side, so that the change of clocks does not hide anything.
17. As a user, I want the hour height to grow with the **Hub** text size, so that titles fit when I use large text.
18. As a user, I want to keep my scroll position when I page to the next or previous week or day, so that I compare the same hours.
19. As a user, I want the opening position back when I switch views or press Today, so that I land somewhere sensible.
20. As a user, I want the month view to show every week the month touches, so that no day is missing.
21. As a user, I want all month rows the same height and filling the view, so that the month looks like a calendar.
22. As a user, I want weekday names over the month columns, so that I know which day a column is.
23. As a user, I want the ISO week number at the start of each month row, so that I can talk about «week 50».
24. As a user, I want a month cell's events to start at the top of the cell, so that rows line up.
25. As a user, I want a multi-day event in the month as a bar that wraps at the end of a week, so that I see its span.
26. As a user, I want «+N more» in a full month cell, and that it opens the day, so that I can reach every event.
27. As a user, I want the mini month and the **CalendarSource**s on the left in every calendar view, so that the layout does not jump when I switch.
28. As a user, I want the week to start on Monday and times in 24-hour form, so that it matches how I read calendars.
29. As a user on a narrow window, I want the grid columns to keep their minimum width and scroll sideways with the header and the all-day row, so that nothing gets unreadable or misaligned.
30. As a user, I want selecting an event and the inspector to work as before, so that the new grid changes how it looks, not what it does.

## Implementation Decisions

- **One time grid for day and week.** The day view's separate renderer goes away. The time grid takes the days to show (one or seven), the **UnifiedEvent**s in view, the **Hub**'s time zone and «now», and the text size factor.
- **Surface geometry seam.** Pure functions on the **Hub**'s surface module compute:
  - minute of the day to vertical offset, and the grid height (24 hours);
  - each timed event's parts per day column: top, height, overlap column and column count, using the existing overlap layout of `xbabel-calendar`;
  - the opening scroll offset from the rule above;
  - the all-day row: bars with first and last day column, slot row, and the «+N» count per day beyond three rows;
  - the month layout: week rows the month touches, the ISO week number per row, per cell the bars and chips with their slot row, and the «+N more» count for a given cell height.

  The drawing code reads the clock and the time zone only through the **Hub** and draws what these functions return.
- **Hour height.** 48 px is a surface token, multiplied by the **Hub** text size factor. Minimum event height is 15 minutes. A card lower than its two-line minimum shows time and title on one line: title and time line heights (16 px and 14 px, both times the text size factor) plus padding and border (10 px). At factor 1.0 that is 40 px, so a 30-minute card (24 px) is one line and a 60-minute card two lines.
- **Splitting.** A timed event is cut at local midnight into one part per day column it touches. Every part carries the **UnifiedEvent** id. An event of 24 hours or more is an all-day bar.
- **Daylight-saving days.** The grid always shows 24 hours of wall-clock time. Events are placed by their local start and end. Events in the repeated autumn hour overlap and get overlap columns.
- **Month.** Week rows from the Monday on or before the 1st to the Sunday on or after the last day: four to six rows. Rows share the height equally. Weekday header and ISO week numbers use the existing localized weekday names and the **InterfaceLanguage**.
- **«+N more»** sets the anchor date to that day and switches to the day view, through the same controller calls the view switch and date navigation use.
- **Scroll position** is kept per view in the shell for the running session. Paging with the arrows keeps it; changing the view or pressing Today resets it to the opening rule. Nothing is saved.
- **Left column** (mini month and **CalendarSource**s) is one shared piece for the day, week, month and agenda views.
- **Narrow windows.** The column floor of ADR-0020 stays. Header, all-day row and grid share one horizontal scroll.
- **Unchanged:** event selection, the inspector, the editor, RSVP, the agenda list, Monday as first day, 24-hour times.

## Testing Decisions

- Tests check positions and counts the geometry returns for given events, time zone, «now» and text size. They do not check how the drawing code builds its elements.
- **Surface seam, time grid:**
  - an event at 06:30 and one at 22:30 both get positions inside the 24-hour grid;
  - a 2-hour event is twice as tall as a 1-hour one; a 10-minute event gets the 15-minute minimum;
  - an event from 22:00 to 02:00 gives two parts in two day columns with the same **UnifiedEvent** id;
  - a 25-hour event and an all-day event become bars; a three-day event is one bar across three columns;
  - four all-day bars on one day give three rows and «+1»;
  - on the autumn daylight-saving day in `Europe/Zurich`, two events in the repeated hour get two overlap columns; on the spring day an event at 03:00 sits at 03:00;
  - the opening offset is 07:00, half an hour before an earlier event in view, and puts «now» in the upper third on today;
  - the hour height at a larger text size is 48 px times its factor.
- **Surface seam, month:**
  - a month that touches six weeks gives six rows and one that touches four gives four;
  - ISO week numbers at a year boundary are right (for example the week of 31 December 2026);
  - a four-day event from Saturday to Tuesday is two bars in two rows in the same slot row;
  - a cell with more events than fit at a given height gives the right «+N more».
- **`HubController`:** «+N more» for a day leaves the **Hub** in the day view on that day.
- **UI and `main.rs`:** each visible control gets a checkbox naming its `ui_calendar` file: the all-day row, «+N more», the week number column, the weekday header, the shared left column in all four views. The tests stay red until those files call the surface functions and the controller.
- **Prior art:** the surface geometry tests of hub-shell-layout (the column floor), the overlap layout tests in `xbabel-calendar`, and the calendar controller tests.
- **Manual:** the owner looks at day, week and month with real **CalendarSource**s, including an all-day event, a multi-day event, an event after 22:00, and a month with six weeks. The result is noted with date.

## Out of Scope

- Creating an event by clicking an empty slot (a backlog item for later).
- Dragging events to move or resize them.
- A setting for the first weekday, 12-hour time, or a time zone different from the **Hub**'s.
- The agenda list itself, apart from the shared left column.
- Work-hours shading.

## Further Notes

- `readme-screenshots` ticket 03 is blocked by this spec's tickets, so the README's week picture shows the new grid.
