# 02: Day view on the shared time grid

**What to build:** The day view becomes one column of the same time grid the week uses, with the hour axis, the same opening offset and the same card rules. The old day renderer with its fixed 520 px height and `(minute-360)/960*480` mapping is removed. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/ui_calendar/grids.rs`, `crates/xbabel-app/src/ui_calendar/week.rs`, `crates/xbabel-app/src/ui_calendar/center.rs`

**Status:** ready-for-agent

- [ ] `render_day_columns` and its private minute mapping are gone; `ui_calendar/center.rs` dispatches the day view to the shared time grid with one day.
- [ ] The day view shows 00–24, the hour axis and the opening offset from ticket 01.
- [ ] Overlapping events in the day view keep their side-by-side layout from `layout_day_events`.
