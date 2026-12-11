# 03: Pictures only for visible tiles

**What to build:** Which streams are converted and whether incoming pictures may repaint is decided from `HubController` state: the current **HubSection**, cockpit and picture-in-picture state, and whether the **Hub** window is visible. Without a visible tile (another **HubSection** without a picture-in-picture tile, or the window hidden) pictures are kept as the newest per stream but not converted and cause no repaint. A picture replaced before it is drawn is never converted. When a tile becomes visible again it shows the newest picture at once. Close as `wontfix` with the reason if ticket 02 does not confirm this cost. See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-app/src/call_pictures.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] `HubController` test: in Chats without a picture-in-picture tile, incoming pictures request no repaint and convert nothing.
- [ ] `HubController` test: with the window hidden, nothing is converted.
- [ ] `CallPictures` test: two pictures for one stream before a draw convert only the second.
- [ ] `HubController` test: switching back to Calls shows the newest picture of each stream without waiting for a new one.
- [ ] Ending the **Call** still clears all pictures, as today.
- [ ] `main.rs` asks the controller before converting or repainting; no visibility logic in drawing code.
