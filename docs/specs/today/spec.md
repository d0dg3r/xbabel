# Feature Spec: Today

**Status:** ready-for-agent

## Problem Statement

Opening xbabel lands in the calendar grid. The next joinable **UnifiedEvent**, a live **Call** or **MeetingStage**, and unread **Conversation**s each live in their own section, so the day is not visible at a glance.

## Solution

**Today** is the **Hub** section shown on open (ADR-0014). It shows the local day's **UnifiedEvent**s, the next joinable **UnifiedEvent** or the live session, and unread **Conversation**s together. Prototype variant A (**Spalten**) won: the slot sits above the agenda, unread **Conversation**s sit in a column on the right. Calendar, Chats, and Calls stay the full work sections.

## User Stories

1. As a user, I want xbabel to open on **Today**, so that the day is the first thing I see.
2. As a user, I want «Heute» in the rail directly above Calendar, so that I can return to **Today** from any section.
3. As a user, I want the palette command «Heute» to open **Today**, so that the command matches the rail.
4. As a user, I want the Heute control inside Calendar to move that grid to the local day and leave me on Calendar, so that the grid and the overview stay distinct.
5. As a user, I want the slot above the agenda and unread **Conversation**s in a column on the right, so that the layout matches the chosen prototype.
6. As a user, I want **Today** to follow the active **Context**, so that Arbeit hides personal **UnifiedEvent**s and **Conversation**s.
7. As a user, I want a live **Call** or **MeetingStage** to stay in the slot when its **Account** is outside the **Context** filter, so that Leave and call actions remain reachable.
8. As a user, I want the agenda to list every **UnifiedEvent** of the local calendar day, so that the day reads as a whole.
9. As a user, I want all-day **UnifiedEvent**s first, ordered by title, then timed ones by start, with the same start ordered by title, so that the list is stable.
10. As a user, I want past **UnifiedEvent**s to remain on the agenda, so that I can still open them.
11. As a user, I want each agenda row to show the time span or «ganztägig», the title, and the color of the first **CalendarSource** on that **UnifiedEvent**, so that rows match the rest of the calendar's source color.
12. As a user, I want an empty agenda to stay visible and say the day is free («Der Tag ist frei»), so that the column does not collapse.
13. As a user, I want the slot to show the earliest **UnifiedEvent** that is still ongoing or starts later today, belongs to the active **Context**, and has a Smart-Join target, so that one join stands out.
14. As a user, I want an in-progress **UnifiedEvent** to beat a later one in the slot, so that the meeting I am already in wins.
15. As a user, I want all-day **UnifiedEvent**s and **UnifiedEvent**s without a join target to stay out of the slot, so that the slot is only for something I can enter.
16. As a user, I want the slot to stay empty after today's last joinable **UnifiedEvent**, including when tomorrow morning has one («Nichts zum Beitreten»), so that **Today** does not peek ahead.
17. As a user, I want a click on the next-event slot to join that **UnifiedEvent** and leave me on **Today**, so that joining does not dump me into the calendar grid.
18. As a user, I want the palette command «Join next meeting» to keep its current behaviour, so that it can still join a later day and switch to Calendar.
19. As a user, I want **Today** to open with nothing selected, so that the right column is the unread list.
20. As a user, I want a click on an agenda row to select that **UnifiedEvent** and replace the agenda with the existing inspector, so that details, RSVP, and Join stay one click away.
21. As a user, I want the unread column to stay put while the inspector is open, so that chats do not disappear behind a third column.
22. As a user, I want «Zur Agenda» and Esc to clear the selection and show the agenda again, so that I can leave the inspector without changing section.
23. As a user, I want Esc to leave the command palette alone while it is open, so that the existing shortcut still closes the palette first.
24. As a user, I want no second agenda inside the inspector, so that switching events means returning to the list.
25. As a user, I want a finished **UnifiedEvent** to open the inspector with details and RSVP and without Join, so that the past is readable.
26. As a user, I want Join on an all-day **UnifiedEvent** with a join target while the local day is still in progress, so that a focus block with a meeting link is enterable from the inspector.
27. As a user, I want Join from the inspector to keep me on **Today**, with the slot showing the live session and the inspector staying on the selected **UnifiedEvent**, so that the overview does not navigate away.
28. As a user, I want leaving **Today** for Calendar, Chats, Calls, Drafts, or Settings to clear the selection, so that coming back shows the agenda.
29. As a user, I want a **Context** change to clear the selection when the **UnifiedEvent** is no longer visible, so that the inspector cannot show a hidden event.
30. As a user, I want agenda and slot to follow the local date while the window stays open past midnight, so that the new day appears without a restart.
31. As a user, I want the unread column to list only **Conversation**s with an unread count, in title order, at most five, so that it matches the Chats list without inventing a recency field.
32. As a user, I want each chat row to show title, account badge, unread count, and the latest line, so that the row is the same information as in Chats.
33. As a user, I want a click on an unread **Conversation** to open Chats on that **Conversation**, so that I can reply from the existing thread.
34. As a user, I want a sixth unread **Conversation** to add the row «Alle Chats», which opens the Chats section, so that the cap is not a dead end.
35. As a user, I want five or fewer unread **Conversation**s to show no «Alle Chats» row, so that the footer only appears on overflow.
36. As a user, I want an empty unread column to stay visible and say nothing is unread («Nichts ungelesen»), so that the column does not collapse.
37. As a user, I want a live **Call** in the slot to offer the same actions as the call banner for that `CallState` (answer and reject while ringing, mute and hangup while dialing or connected), so that **Today** does not invent a second control set.
38. As a user, I want a click on the live slot's background not to join a meeting, so that answer, reject, mute, hangup, and leave are the only actions there.
39. As a user, I want a **MeetingStage** in the slot to show its title, that it is running, and Leave, so that I can exit it from **Today**.
40. As a user, I want a **Call** to take the slot ahead of an open **MeetingStage**, with the **MeetingStage** kept as a second line that still offers Leave, so that an incoming call does not hide the meeting.
41. As a user, I want the slot to fall back to the **MeetingStage** when the **Call** ends, and to the next **UnifiedEvent** when no session remains, so that the slot always shows the most urgent thing.
42. As a user, I want no second 5-minute reminder banner on **Today**, so that the slot is that reminder.
43. As a user, I want the reminder banner to keep appearing on the other sections, so that those sections do not lose it.
44. As a user, I want the desktop notification and Quiet Hours to stay as they are, so that **Today** does not change notification policy.
45. As a user, I want the stage bar to stay on the other sections and not duplicate the slot on **Today**, so that Leave has one place per section.
46. As a user, I want creating or editing a **UnifiedEvent** to keep using the Calendar editor, including palette «Neues Ereignis», so that **Today** grows no editor.
47. As a user, I want «Heute» to mean the same local calendar day the calendar already uses, so that the overview and the grid agree.

## Implementation Decisions

- **ADR-0014** and glossary term **Today**. Prototype `spikes/today-variants` variant A is the layout; B and C are not built.
- **One module, the Hub controller.** It exposes the **Today** model: local-day agenda, slot (empty, next **UnifiedEvent**, **Call**, **MeetingStage**, or **Call** plus **MeetingStage** line), capped unread **Conversation**s, and the selected **UnifiedEvent**. The GPUI shell renders that model as slot, agenda-or-inspector, and unread column. It does not decide join rules or sort order.
- **Local day** uses the same local calendar date the calendar already uses. Callers pass `now`, as join already does, so midnight rollover is a new `now` on the same model.
- **Startup section** is **Today**. Palette «Heute» sets that section. The calendar Heute control only moves the calendar anchor and does not change section.
- **Palette «Join next meeting»** stays the existing command: next **UnifiedEvent** with a join target from `now` onward, including beyond today, then Calendar and select. The slot uses the stricter today-only rule and does not change section.
- **Join** from the slot or the inspector uses the existing meeting-join path for that **UnifiedEvent** id. An active **Call** still blocks a new **MeetingStage** join.
- **Slot priority:** active **Call** first (existing single call banner and its actions), else active **MeetingStage** with Leave, else the slot **UnifiedEvent**, else empty. A **Call** does not clear the **MeetingStage**; the stage remains the second line until Leave.
- **Unread** reuses the Chats list order (title) and the existing **Context** filter, then keeps `unread_count > 0`, then the first five. No activity timestamp is added.
- **Selection** is cleared when leaving **Today**, and when a **Context** change hides the selected **UnifiedEvent**. Esc clears it only while the palette is closed. «Zur Agenda» is that same clear.
- **Inspector** is the existing event inspector (details, RSVP, Join). Join is offered only when the **UnifiedEvent** has a join target and is either all-day on the local day still in progress, or timed with `end` still after `now`. RSVP stays available on past events.
- **Reminder banner** is omitted while the section is **Today**. Desktop notification and Quiet Hours are unchanged. The stage bar is omitted on **Today** and kept on other sections.
- **Copy** on the shell: «Heute», «ganztägig», «Der Tag ist frei», «Nichts zum Beitreten», «Nichts ungelesen», «Zur Agenda», «Alle Chats», «Verlassen».
- **No schema change.** No new secrets. No editor on **Today**.

## Testing Decisions

A good test asserts what the Hub controller returns and how section, selection, join, and the slot change. It does not render GPUI, sort by a timestamp the model does not have, or launch Chromium.

The only seam is the Hub controller, exercised with fakes and a fixed `now`, the same way visible events, visible **Conversation**s, palette commands, RSVP, and meeting join are already tested.

Cover at least: open on **Today**; palette «Heute» versus the calendar Heute control; agenda membership, order, and the empty day; slot choice including in-progress, all-day exclusion, no-join exclusion, and end of day; **Context** filtering of agenda, slot, and unread, with a live **Call** or **MeetingStage** still present; unread cap and title order; selection clear on leave and on **Context** change; join from **Today** staying on **Today**; palette «Join next meeting» still switching to Calendar; **Call** ahead of **MeetingStage** with the stage line kept; Join hidden on a past timed **UnifiedEvent** and offered on an all-day one with a link.

Shell copy and column placement follow the controller model. They are not a second automated seam.

## Out of Scope

- Layouts B and C from the prototype.
- A recency field or «newest first» unread order.
- An event editor, drag-to-create, or RSVP policy that differs from the existing inspector.
- Changing palette «Join next meeting», Quiet Hours, or the desktop notification.
- A second reminder banner or a second stage bar on **Today**.
- Mail, a new chat provider, or Babelfish drafts as part of this surface.

## Further Notes

- Glossary: **Today**, **Hub**, **Context**, **UnifiedEvent**, **CalendarSource**, **Conversation**, **Call**, **MeetingStage**, **Account**.
- Prototype verdict: `spikes/today-variants`, variant A. The HTML stays throwaway.
- Tickets: `docs/specs/today/issues/01`–`06`. Frontier is `01`.
