# 07: Today paints with one clock read

**What to build:** **Today** reads the clock once per paint and passes it to the slot, the actions and the agenda, so slot and actions always agree. The action paint list no longer panics on a missing or surplus paint (audit A26). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/ui_calendar/mod.rs`, `crates/xbabel-app/src/ui_calendar/today.rs`, `crates/xbabel-app/src/ui_calendar/today_slot.rs`

**Status:** ready-for-agent

- [ ] `ui_calendar` action paints: taking more paints than were built returns the neutral button paint instead of panicking, and finishing with paints left over does not panic.
- [ ] `ui_calendar/today.rs` + `today_slot.rs`: the Today actions are computed from the same `now` the slot paint uses (one `Local::now()` per paint; the actions function takes `now`), checked by a test that builds actions for a time just before and just after an event start and matches the slot for that same time.
