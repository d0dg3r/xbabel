# 04: At most one repaint per frame

**What to build:** While a tile is visible, picture arrivals mark a pending repaint instead of calling `notify` each time; the **Hub** repaints at most once per frame, however many pictures arrive across all streams. Other live Teams events (state, **Participant**s, mute, **Conversation** messages) keep their immediate repaint. Close as `wontfix` with the reason if ticket 02 does not confirm this cost. See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`

**Status:** wontfix

- [ ] `HubController` test: 40 pictures across four streams within one frame request one repaint.
- [ ] `HubController` test: a **Call** state change still requests a repaint at once, also between pictures.
- [ ] The live event loop in `main.rs` uses the controller's pending repaint flag; `frame-budget.sh --call` shows at most one draw per vsync in Calls.

## Comments

- 2026-12-11: Closed as `wontfix`, as this ticket asks when ticket 02 does not confirm its cost. The attribution of [02](02-attribute-the-cost.md) put the cost elsewhere: the in-call chat widget and Chats fetched messages and read receipts over the network, blocking, in render (fixed in [07](07-call-chat-without-network-in-render.md) and [08](08-read-receipts-without-network-in-render.md)). With those fixes, a real Teams Org **Call** with video drew at p50 5.8–7.7 ms and p95 6.9–8.9 ms (slowest frame 20 ms), against p50 105–190 ms before. The picture path alone, under the synthetic load of [01](01-call-load-for-frame-budget.md) (three cameras at 1280×720 and one screen share, 30 fps each), stayed inside the budget: all sections draw p95 10.2 ms, Calls p95 13.6 ms. No measurement shows a cost for repaints per picture: Calls under the synthetic load drew at p95 13.6 ms with all pictures repainting. If a later measurement shows the picture path over the budget, reopen this ticket with that measurement.

- 2026-12-11, later: the acceptance run on main found Calls at draw p95 20.6–20.8 ms under the synthetic load. A bisect put that on the companion widget layout of 5b4bc1cc8, not on the picture path; fixed in [10](10-widget-body-without-content-measure.md). After 10, Calls draws at p50 4.3 ms and p95 9.7 ms with all four streams, so `wontfix` stands.
