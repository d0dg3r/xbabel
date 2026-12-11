# 07: The in-call chat reads only Hub state

**What to build:** `HubController::call_chat_lines` reads only state the **Hub** already holds and never calls a **ChatProvider**.

Ticket 02 measured why this matters: the Call Cockpit chat widget calls `call_chat_lines` on every render, and that calls `ChatProvider::open_stream` → `latest_messages`. The fetch is a blocking HTTP round trip on the UI side, about 100–180 ms per frame during a real Teams Org **Call**.

The fix:
- **First load:** the latest messages of the **Call**'s **Conversation** are fetched once, off the UI side, when that **Conversation** becomes known. Use the same path an opened **Conversation** uses to load its history without blocking the UI.
- **Later messages:** live events and the existing caches keep the lines current.
- **While the first load is pending:** the widget shows what the **Hub** already has (live lines, an open **Conversation** of the same id) and asks for no repaint loop.
- **Chats:** check every other render-time caller of `open_stream`, `latest_messages` and `older_messages` in `crates/xbabel-app/src/ui_*` and render helpers, because Chats was slow during the **Call** too (ticket 02, unmeasured). Move each one onto **Hub** state the same way, or note under `## Comments` why it does not run per frame.

See [spec](../spec.md) and the attribution in [02](02-attribute-the-cost.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/chats/conversation_actions.rs`, `crates/xbabel-app/src/controller/chats/` (the module that loads a **Conversation**'s history), `crates/xbabel-app/src/ui_call_cockpit/widgets.rs`

**Status:** done

- [x] `HubController` test: with an active **Call** whose **Conversation** is known, calling `call_chat_lines` many times makes no **ChatProvider** call. Use a counting test **ChatProvider**.
- [x] `HubController` test: when the **Call**'s **Conversation** becomes known, its latest messages are requested exactly once, through the non-blocking load path, and appear in `call_chat_lines` once the load completes.
- [x] `HubController` test: a live message for the **Call**'s **Conversation** appears in `call_chat_lines` without a new fetch.
- [x] No render-time caller of `open_stream`, `latest_messages` or `older_messages` is left in UI code. Each remaining caller is named under `## Comments` with why it is not per frame.
- [x] `./scripts/dev/frame-budget.sh --call 3 3` stays inside the budget, as in ticket 01.
- [x] **Manual:** during a real Teams Org **Call** with video, draw p50 in Calls is below 16 ms (it was 105–190 ms). Measured with `ZED_MEASUREMENTS` and noted under `## Comments` with date.

## Comments

- 2026-12-11: Implemented on `ticket-call-frame-budget-07`.
  - **Render reads only Hub state.** `call_chat_lines` starts from the stored first load (`controller/chats/call_chat_history.rs`), then live lines, then an open **Conversation** of the same id. It calls no **ChatProvider**.
  - **First load.** No existing path loads an opened **Conversation**'s history off the UI side: `open_conversation` reads `open_stream` on the caller, once per click. So the first load reuses the begin/take pattern of the background inbox refresh and the direct presence lookup: two new `ChatProvider` methods, `begin_background_latest_messages` (default `false`) and `take_background_latest_messages` (default `None`). The one-second tick calls `HubController::poll_call_chat_history` (`hub_tick.rs`). Once the **Call**'s **Conversation** is listed, it starts one load. On a later tick it takes the finished load and repaints once. While the load is pending, nothing asks for a repaint. A **ChatProvider** without a background load (fixtures, Teams Personal for now) is read once on the tick, never per frame. Teams Org loads on a background worker (`org_chat/org_history.rs`). The chatsvc history reads moved there too, and `org_chat/mod.rs` shrank from 1279 to 1266 lines.
  - **Tests** (`controller/chats/tests/call_chat_history.rs`, each red first): 30 renders make 0 **ChatProvider** reads (red: 60); three ticks start exactly one background load and read nothing on the caller; the finished Teams Org load shows in the in-call chat (red: empty); a live message shows without a fetch (red against the old fetching `call_chat_lines`: 2 reads); a **ChatProvider** without a background load is read once on the tick; the first load waits until the **Call**'s **Conversation** is listed.
  - **Other callers of `open_stream`, `latest_messages` and `older_messages` in the app.** None runs per frame:
    - `open_conversation.rs` `open_conversation_unread`: once per open (click, palette, Today, Drafts).
    - `open_conversation.rs` `load_older_open_lines`: «Weitere laden» only, and no UI caller today.
    - `conversation_actions.rs` `refresh_open_thread_lines`: after an edit or a soft delete.
    - `open_send.rs`: after a send to a **Channel**.
    - `screenshot_fixture/mod.rs`: once, when a named screen state is applied.
    - `call_chat_history.rs`: the fallback read, once per **Call** **Conversation**, on the tick.
  - **Found, not fixed here: Chats reads receipts over the network on every render.** `ui_calendar/chat_thread.rs` calls `HubController::open_read_receipts` in render. Teams Org `read_receipts` is a blocking `run_on_runtime` chatsvc fetch, the same shape as the cause in ticket 02. With video pictures repainting the **Hub** many times a second, that is the likely cause of the slow Chats during the **Call**. It needs its own ticket (receipts loaded off the UI side and kept in **Hub** state). `open_typing_hints`, also called in render (Chats and the cockpit), reads only memory for Teams Org and fails at once for Teams Personal.
  - **Left open:** `frame-budget.sh --call 3 3` starts the app on the owner's live desktop, so the agent did not run it; the coordinator runs it. The manual box needs a real Teams Org **Call**.
- 2026-12-11: **Manual, real Teams Org Call** (owner's desktop, dev profile, `feat/public-launch` at c6d301262, so with 07 and 08). A meeting was opened from the **Hub** and joined from a phone with the camera on; the owner went through Calls, then Chats with an open **Conversation**, then back to Calls. Draw times were measured with `ZED_MEASUREMENTS` in 20 s buckets during the **Call**:
  - draw p50 5.8–7.7 ms, p95 6.9–8.9 ms, slowest frame 20 ms;
  - before the fix it was p50 105–190 ms, p95 130–210 ms, slowest 278 ms.

  The owner saw the video and judged the **Call** good.
  - **Observed, not yet explained:**
    - Only 2–6 frames per second were drawn, with gaps up to 4.3 s.
    - chatsvc answered `HTTP 429 Throttled (10 per minute)` twice during the **Call**. Whether the new background loads add to it is not measured.
  - `frame-budget.sh --call 3 3` was still not run after the fix.
- 2026-12-11: `frame-budget.sh --call 3 3` on main (cd735dd84), dev profile, `/proc/loadavg` before `1.74 4.08 5.26`, after `2.44 3.87 5.09`: GREEN, all sections draw p95 10.9 ms, no stall over 100 ms (gap max 87.6 ms in Drafts). Calls alone was at p95 20.6 ms; that came from the widget layout of 5b4bc1cc8, not from this ticket, and is fixed in [10](10-widget-body-without-content-measure.md) (after 10: all p95 7.9 ms, Calls p95 9.7 ms).
