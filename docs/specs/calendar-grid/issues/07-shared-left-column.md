# 07: Shared left column in all four views

**What to build:** The left column with the mini month and the **CalendarSource** list, today only in the week view, is shared by day, week, month and agenda. It is one component rendered by the center dispatch, not per view. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/ui_calendar/week.rs`, `crates/xbabel-app/src/ui_calendar/center.rs`, `crates/xbabel-app/src/ui_calendar/grids.rs`

**Status:** ready-for-agent

- [ ] The rail moves out of `ui_calendar/week.rs`; `ui_calendar/center.rs` renders it next to every view.
- [ ] Day, month and agenda show the same mini month and **CalendarSource** toggles as the week; toggling a source in any view filters all of them.
