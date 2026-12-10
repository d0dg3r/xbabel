# 02: Day view on the shared time grid

**What to build:** The day view becomes one column of the same time grid the week uses, with the hour axis, the same opening offset and the same card rules. The old day renderer with its fixed 520 px height and `(minute-360)/960*480` mapping is removed. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/ui_calendar/grids.rs`, `crates/xbabel-app/src/ui_calendar/week.rs`, `crates/xbabel-app/src/ui_calendar/center.rs`

**Status:** done

- [x] `render_day_columns` and its private minute mapping are gone; `ui_calendar/center.rs` dispatches the day view to the shared time grid with one day.
- [x] The day view shows 00–24, the hour axis and the opening offset from ticket 01.
- [x] Overlapping events in the day view keep their side-by-side layout from `layout_day_events`.

## Comments

- 2026-12-10 (implementer): `ui_calendar/week.rs` now has `render_time_grid(days, …)`; `render_week_grid` passes the seven stage days, `ui_calendar/center.rs` passes `&[self.hub.anchor_date()]` for the day view. `render_day_columns` and its `(minute-360)/960*480` mapping are removed from `grids.rs` (shell scans in `controller/tests/calendar_shell.rs`). The day view also shows the week's left rail, since the rail is drawn by the shared grid; ticket 07 moves it to the center dispatch. Overlap: surface test `overlapping_events_in_the_one_day_grid_sit_side_by_side` and shell scan that cards read `part.overlap_column` (both green on first run, they lock the shared path). The scroll seed key is now (first day, column count), so week ↔ day reopens at the opening offset; ticket 04 still owns keeping it while paging.
