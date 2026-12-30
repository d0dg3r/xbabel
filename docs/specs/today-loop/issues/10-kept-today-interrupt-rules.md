# 10: Kept Today interrupt rules

**What to build:** The interrupt band keeps the **Today** rules this loop does not replace: empty after today's last joinable **UnifiedEvent**, in-progress before later, all-day and no-join-target out of the band, **Call** ahead of **MeetingStage**, no second 5-minute reminder on **Today**, reminder banner still on browse surfaces, local date past midnight, and palette «Join next meeting» unchanged.

**Blocked by:** 03 Today first glance is the companion layout

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/ui_calendar/today_slot.rs`, `crates/xbabel-app/src/controller/palette.rs`

**Status:** ready-for-agent

- [ ] **Hub**: the slot stays empty after today's last joinable **UnifiedEvent**. **Today** does not peek ahead.
- [ ] **Hub**: an in-progress **UnifiedEvent** beats a later one on the interrupt band.
- [ ] **Hub**: all-day **UnifiedEvent**s and **UnifiedEvent**s without a join target stay out of the interrupt band.
- [ ] **Hub**: a **Call** takes the interrupt band ahead of an open **MeetingStage**. The **MeetingStage** stays as a second line that still offers Leave.
- [ ] **Hub**: **Today** shows no second 5-minute reminder banner. The interrupt band is that reminder.
- [ ] **Hub**: the reminder banner still appears on browse surfaces.
- [ ] **Hub**: agenda and interrupt follow the local date while the window stays open past midnight.
- [ ] **Hub**: palette «Join next meeting» keeps its current behaviour, including joining a later day and switching to Calendar.
- [ ] Headless test on `HubController` at the seam each checkbox names.
