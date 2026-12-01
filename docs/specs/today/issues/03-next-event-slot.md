# 03: Next-event slot

**What to build:** Above the agenda, the slot shows the earliest **UnifiedEvent** that is still ongoing or starts later on the local day, belongs to the active **Context**, and has a Smart-Join target. An in-progress event beats a later one. All-day events and events without a join target never occupy the slot. After the last such event the slot stays empty («Nichts zum Beitreten»), even when tomorrow has a joinable event. Activating the slot joins that **UnifiedEvent** and leaves the section on **Today**. Palette «Join next meeting» keeps its current behaviour: it may join a later day and still switches to Calendar.

**Blocked by:** 02: Local-day agenda

**Status:** ready-for-agent

- [ ] The slot picks the earliest eligible **UnifiedEvent** (ongoing before later, today only, **Context**, join target).
- [ ] All-day events and events without a join target are not the slot.
- [ ] When none remain today, the slot is empty, including when a later day has a joinable event.
- [ ] Joining from the slot stays on **Today**.
- [ ] Palette «Join next meeting» still selects a later day's event and switches to Calendar.
