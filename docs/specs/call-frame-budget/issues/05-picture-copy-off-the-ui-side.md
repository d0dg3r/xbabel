# 05: Picture copy off the UI side

**What to build:** Only if ticket 02 shows the byte copy or the BGRA conversion as a cost: move the copy and conversion of pictures off the UI side, so the main loop only swaps in finished images. Otherwise close as `wontfix` with the numbers from ticket 02. See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/call_pictures.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`

**Status:** wontfix

- [x] Either the ticket is `wontfix` with the quoted numbers from ticket 02, or:
- [ ] `CallPictures` test: a finished image handed in from the background is shown, and the image it replaces is dropped through `ImageDropHook`.
- [ ] No picture bytes are cloned on the UI side for a stream that is drawn.

## Comments

- 2026-12-11: Closed as `wontfix`, as this ticket asks when ticket 02 does not confirm its cost. The attribution of [02](02-attribute-the-cost.md) put the cost elsewhere: the in-call chat widget and Chats fetched messages and read receipts over the network, blocking, in render (fixed in [07](07-call-chat-without-network-in-render.md) and [08](08-read-receipts-without-network-in-render.md)). With those fixes, a real Teams Org **Call** with video drew at p50 5.8–7.7 ms and p95 6.9–8.9 ms (slowest frame 20 ms), against p50 105–190 ms before. The picture path alone, under the synthetic load of [01](01-call-load-for-frame-budget.md) (three cameras at 1280×720 and one screen share, 30 fps each), stayed inside the budget: all sections draw p95 10.2 ms, Calls p95 13.6 ms. No measurement shows the byte copy or the BGRA conversion as a cost: the whole picture path in Calls stays at p95 13.6 ms under the synthetic load. If a later measurement shows the picture path over the budget, reopen this ticket with that measurement.

- 2026-12-11, later: the acceptance run on main found Calls at draw p95 20.6–20.8 ms under the synthetic load. A bisect put that on the companion widget layout of 5b4bc1cc8, not on the picture path; fixed in [10](10-widget-body-without-content-measure.md). After 10, Calls draws at p50 4.3 ms and p95 9.7 ms with all four streams, so `wontfix` stands.
