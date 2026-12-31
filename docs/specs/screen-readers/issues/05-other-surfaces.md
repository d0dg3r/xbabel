# 05: Every other surface has names

**What to build:** Rail, **Today**, calendar, People, Drafts, palette and **Settings** follow. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** the remaining `crates/xbabel-app/src/ui_*` files

**Status:** done

- [x] `ui_*.rs` seam: each rail icon is a tab with its name and unread state; the open one is selected.
- [x] `ui_*.rs` seam: an event is read with title, day, time and whether it can be joined.
- [x] `ui_*.rs` seam: rows and buttons of People, Drafts and the palette have names.
- [x] `ui_*.rs` seam: fields and switches of **Settings** have the name of their label, and a switch its state.
- [x] The allowlist of ticket 01 is empty and removed.

## Notes

- The rail is the menu of the title bar since the Today loop; its entries say name, unread count and which one is open.
