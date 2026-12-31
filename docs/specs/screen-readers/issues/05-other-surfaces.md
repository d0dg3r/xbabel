# 05: Every other surface has names

**What to build:** Rail, **Today**, calendar, People, Drafts, palette and **Settings** follow. See [spec](../spec.md).

**Blocked by:** 01 and the Today loop on `main`, which rebuilds rail and **Today**

**Touches:** the remaining `crates/xbabel-app/src/ui_*` files

**Status:** ready-for-agent

- [ ] `ui_*.rs` seam: each rail icon is a tab with its name and unread state; the open one is selected.
- [ ] `ui_*.rs` seam: an event is read with title, day, time and whether it can be joined.
- [ ] `ui_*.rs` seam: rows and buttons of People, Drafts and the palette have names.
- [ ] `ui_*.rs` seam: fields and switches of **Settings** have the name of their label, and a switch its state.
- [ ] The allowlist of ticket 01 is empty and removed.
