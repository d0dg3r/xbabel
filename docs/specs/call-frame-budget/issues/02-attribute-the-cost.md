# 02: Attribute the cost during a Call

**What to build:** Find where the frame time goes under the load of ticket 01, before any fix. Use the method of review-follow-ups 02 (`docs/agents/frame-budget.md`): `[DEBUG-…]` timings around the suspects, leaving parts out of the tree, gdb stack samples of the GPUI main loop. Quote the attribution under `## Comments` and say which of tickets 03, 04 and 05 it confirms. If the cost sits in GPUI itself rather than **Hub** code, stop and report. Debug timings are removed before commit. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** none committed (debug probes are removed)

**Status:** ready-for-human

- [ ] The attribution covers at least: repaint count per second, picture conversion and upload, the byte copy on the UI side, and the render of the current **HubSection**, each with its measured share.
- [ ] It is measured in Chats (no tile visible) and in Calls (tiles visible).
- [x] The comment names for each of tickets 03, 04 and 05: confirmed, or not confirmed with the numbers.
- [x] `git grep DEBUG-` finds nothing new.

## Comments

- 2026-12-11: Deferred by the owner until the README pictures are done. The synthetic load of ticket 01 stayed inside the budget (all-sections draw p95 10.2 ms, Calls p95 13.6 ms), so attribution needs a measurement during a real Teams Org **Call**, which takes the owner's desktop.
- 2026-12-11: Measured during a real Teams Org **Call** (owner's desktop, dev profile, branch `feat/public-launch`). A meeting was opened from the **Hub**, and a phone joined it with the camera on. Draw times came from GPUI `ZED_MEASUREMENTS` with a wall-clock prefix. The frame probe was off, because it would switch sections under the owner's hands.
  - **Reproduced, worse than the spec's figure:**
    - Before the **Call**: draw p50 6 ms.
    - During the **Call**: p50 105–190 ms, p95 130–210 ms, about 5–9 frames per second.
    - After hanging up: 6.6 ms.
  - **Waiting, not computing.** In a 32 s window the **Hub** drew 215 frames that took 30.8 s together. `perf record` over the same window saw the UI loop on the CPU for only about 2.5 s; the other 3,950 samples were in audio (`threaded-ml` 20 %), `camera` (17 %), tokio and webrtc threads.
  - **Where it waits.** I took 20 `gdb` snapshots of the UI loop, one per second, during a second **Call** while the **Hub** showed Calls. In 14 of them the UI loop is in `futex_wait`, and all 14 have the same stack:
    `render_calls` → `render_call_cockpit` (`ui_call_cockpit/dial.rs:161`) → `render_cockpit_chat_body` (`ui_call_cockpit/widgets.rs:245`) → `HubController::call_chat_lines` (`controller/chats/conversation_actions.rs:219`) → `ChatProvider::open_stream` → `TeamsOrgLibraryChat::latest_messages` (`xbabel-teams/src/org_chat/mod.rs:668`) → `run_on_runtime` → tokio `block_on` of an HTTP fetch of the latest messages.
  - **Cause.** The in-call chat widget fetches the **Conversation**'s latest messages over the network, blocking, on the UI side, every time it renders. In the other 6 snapshots the UI loop was idle in `epoll`. The cost is in **Hub** code, not in GPUI.
  - **Tickets 03, 04 and 05: not confirmed.** The picture path under the synthetic load of ticket 01 costs at most p95 13.6 ms per frame in Calls; the blocking fetch costs about 100–180 ms. Pictures only for visible tiles (03), one repaint per frame (04) and the copy off the UI side (05) cannot remove a network round trip in render.
  - **Fix direction, for a new ticket.** `call_chat_lines` must read only **Hub** state. The latest messages are fetched once, off the UI side, when the **Call**'s **Conversation** becomes known. After that, live events and the open-**Conversation** cache keep them current, as for an open **Conversation**.
  - **Still open on this ticket:**
    - Repaint rate and picture-conversion share were not separated per **HubSection**.
    - Chats was slow during the first **Call** as well (100–190 ms in all 20 s buckets), but no snapshot was taken there, so whether Chats has the same cause is not measured.

