# 04: Scroll position kept while paging

**What to build:** The vertical scroll position of the time grid is kept per view for the session. Paging with ‹ › keeps it; switching the view or pressing «Today» resets it to the opening offset from ticket 01. Nothing is persisted. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/ui_calendar/week.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] Paging forward and back in `ui_calendar/week.rs` keeps the vertical offset; the scroll handle lives in the shell state in `main.rs`, one per view.
- [ ] Switching day ↔ week or pressing «Today» resets the offset to the opening offset.
- [ ] Nothing about the scroll position is written to the store.
