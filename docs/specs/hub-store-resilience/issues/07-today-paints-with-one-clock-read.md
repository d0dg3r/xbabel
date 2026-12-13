# 07: Today paints with one clock read

**What to build:** **Today** reads the clock once per paint and passes it to the slot, the actions and the agenda, so slot and actions always agree. The action paint list no longer panics on a missing or surplus paint (audit A26). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/ui_calendar/mod.rs`, `crates/xbabel-app/src/ui_calendar/today.rs`, `crates/xbabel-app/src/ui_calendar/today_slot.rs`

**Status:** done

- [x] `ui_calendar` action paints: taking more paints than were built returns the neutral button paint instead of panicking, and finishing with paints left over does not panic.
- [x] `ui_calendar/today.rs` + `today_slot.rs`: the Today actions are computed from the same `now` the slot paint uses (one `Local::now()` per paint; the actions function takes `now`), checked by a test that builds actions for a time just before and just after an event start and matches the slot for that same time.

## Comments

- 2026-12-13: Done. `TodayPaints` carries the frame's `now`; `render_center` reads `Local::now()` once and passes it to `today_actions_for(hub, now)` (a free function replacing the view method), the slot, the agenda and the inspector's join check. Past the last paint `take()` returns the neutral `Other` paint, and `finish()` drops leftovers. Tests `ui_calendar::today_paints_tests::…` and `today_actions_follow_the_slot_for_the_time_they_are_given` went RED against the old `expect`/`Local::now()` (restored temporarily), then GREEN.
