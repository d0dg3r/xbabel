# 03: Pictures only for visible tiles

**What to build:** Which streams are converted and whether incoming pictures may repaint is decided from `HubController` state: the current **HubSection**, cockpit and picture-in-picture state, and whether the **Hub** window is visible. Without a visible tile (another **HubSection** without a picture-in-picture tile, or the window hidden) pictures are kept as the newest per stream but not converted and cause no repaint. A picture replaced before it is drawn is never converted. When a tile becomes visible again it shows the newest picture at once. Close as `wontfix` with the reason if ticket 02 does not confirm this cost. See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-app/src/call_pictures.rs`, `crates/xbabel-app/src/main.rs`

**Status:** wontfix

- [ ] `HubController` test: in Chats without a picture-in-picture tile, incoming pictures request no repaint and convert nothing.
- [ ] `HubController` test: with the window hidden, nothing is converted.
- [ ] `CallPictures` test: two pictures for one stream before a draw convert only the second.
- [ ] `HubController` test: switching back to Calls shows the newest picture of each stream without waiting for a new one.
- [ ] Ending the **Call** still clears all pictures, as today.
- [ ] `main.rs` asks the controller before converting or repainting; no visibility logic in drawing code.

## Comments

- 2026-12-11: Closed as `wontfix`, as this ticket asks when ticket 02 does not confirm its cost. The attribution of [02](02-attribute-the-cost.md) put the cost elsewhere: the in-call chat widget and Chats fetched messages and read receipts over the network, blocking, in render (fixed in [07](07-call-chat-without-network-in-render.md) and [08](08-read-receipts-without-network-in-render.md)). With those fixes, a real Teams Org **Call** with video drew at p50 5.8–7.7 ms and p95 6.9–8.9 ms (slowest frame 20 ms), against p50 105–190 ms before. The picture path alone, under the synthetic load of [01](01-call-load-for-frame-budget.md) (three cameras at 1280×720 and one screen share, 30 fps each), stayed inside the budget: all sections draw p95 10.2 ms, Calls p95 13.6 ms. No measurement shows a cost for converting pictures of hidden tiles: Chats under the synthetic load drew at p95 5.4 ms. If a later measurement shows the picture path over the budget, reopen this ticket with that measurement.
