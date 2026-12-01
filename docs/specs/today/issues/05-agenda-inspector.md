# 05: Inspector on the agenda

**What to build:** **Today** opens with nothing selected, so the agenda is visible. Clicking an agenda row selects that **UnifiedEvent** and replaces the agenda with the existing inspector (details, RSVP, Join). The unread column stays. «Zur Agenda» clears the selection. Esc does the same while the command palette is closed, and still closes the palette when it is open. There is no second agenda inside the inspector. Leaving **Today** clears the selection. A **Context** change clears it when the **UnifiedEvent** is no longer visible. A finished timed **UnifiedEvent** offers RSVP and no Join. An all-day **UnifiedEvent** with a join target offers Join while the local day is still in progress. Join from the inspector stays on **Today** and leaves the selection in place.

**Blocked by:** 02: Local-day agenda, 03: Next-event slot

**Status:** ready-for-agent

- [ ] **Today** starts with no selected **UnifiedEvent**.
- [ ] Selecting a row exposes that **UnifiedEvent** for the inspector and hides the agenda list until the selection clears.
- [ ] «Zur Agenda» and Esc (palette closed) clear the selection.
- [ ] Esc while the palette is open closes the palette and keeps the selection.
- [ ] Leaving **Today**, or a **Context** change that hides the event, clears the selection.
- [ ] A timed **UnifiedEvent** whose end is at or before `now` has no Join. An all-day one with a join target has Join while that local day is in progress.
- [ ] Join from the selected **UnifiedEvent** stays on **Today** and keeps the selection.
