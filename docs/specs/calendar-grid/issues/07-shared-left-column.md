# 07: Shared left column in all four views

**What to build:** The left column with the mini month and the **CalendarSource** list, today only in the week view, is shared by day, week, month and agenda. It is one component rendered by the center dispatch, not per view. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/ui_calendar/week.rs`, `crates/xbabel-app/src/ui_calendar/center.rs`, `crates/xbabel-app/src/ui_calendar/grids.rs`

**Status:** done

- [x] The rail moves out of `ui_calendar/week.rs`; `ui_calendar/center.rs` renders it next to every view.
- [x] Day, month and agenda show the same mini month and **CalendarSource** toggles as the week; toggling a source in any view filters all of them.

## Comments

- 2026-12-10 (implementer): The rail moved out of `ui_calendar/week.rs` into `ui_calendar/left_column.rs` (`calendar_left_column(view_body, cx)`); `ui_calendar/center.rs` builds `view_body` from the view match and wraps it once, so day, week, month and agenda share it (shell scans in `controller/tests/calendar_shell.rs`). Each source row is a toggle calling `HubController::toggle_calendar_source_shown`: a session-only set of hidden sources that `visible_events` leaves out, so all four views and anything else reading `visible_events` (Today, palette) drop that source's events. It does not touch the **Settings** `enabled` flag, so the source keeps syncing; nothing is saved. `calendar_stage` keeps a hidden source listed with `shown = false` (outlined swatch, muted name) so it can be shown again. Hub tests: `a_source_hidden_in_the_left_column_leaves_every_calendar_view`, `a_hidden_source_stays_in_the_left_column_marked_not_shown` in `controller/calendar.rs`. Not checked by eye in the running app.
