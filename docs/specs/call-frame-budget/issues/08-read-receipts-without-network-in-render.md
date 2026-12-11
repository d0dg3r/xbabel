# 08: Read receipts read only Hub state

**What to build:** `HubController::open_read_receipts` reads only state the **Hub** already holds and never calls a **ChatProvider** while drawing.

Today `ui_calendar/chat_thread.rs` calls it on every render of an open **Conversation**, and for Teams Org `read_receipts` is a blocking `run_on_runtime` chatsvc fetch. That is the same shape as the cause measured in [02](02-attribute-the-cost.md), and the likely reason Chats was slow during a **Call** (found in [07](07-call-chat-without-network-in-render.md)).

The fix uses the begin/take pattern of ticket 07 (`begin_background_*` / `take_background_*` on `ChatProvider`, polled from the tick):
- **When to load:** receipts are loaded off the UI side when a **Conversation** opens, and again when a message is sent or arrives in it.
- **Where they live:** they are kept per **Conversation** in **Hub** state.
- **What render shows:** the last known receipts, or none while the first load is pending.

See [spec](../spec.md).

**Blocked by:** 07

**Touches:** `crates/xbabel-app/src/controller/chats/conversation_actions.rs`, `crates/xbabel-app/src/controller/chats/`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-teams/src/org_chat/`

**Status:** ready-for-human

- [x] `HubController` test: with an open **Conversation**, calling `open_read_receipts` many times makes no **ChatProvider** call (counting test **ChatProvider**).
- [x] `HubController` test: opening a **Conversation** starts exactly one background receipt load; the finished load shows in `open_read_receipts` after a tick, with one repaint.
- [x] `HubController` test: a new message in the open **Conversation** starts one new receipt load.
- [x] No render-time caller of `read_receipts` is left in UI code.
- [x] **Manual:** during a real Teams Org **Call** with video, draw p50 in Chats with an open **Conversation** is below 16 ms. Noted under `## Comments` with date.

## Comments

- 2026-12-11: Implemented on `ticket-call-frame-budget-08`.
  - **Render reads only Hub state.** `open_read_receipts` returns the last known receipts of that id from `controller/chats/open_read_receipts.rs` (a map per **Conversation** or **Channel**), or none while the first load is pending. It no longer returns a `Result` and calls no **ChatProvider**.
  - **When it loads.** `HubController::poll_open_read_receipts` runs on the one-second tick (`hub_tick.rs`), beside `poll_call_chat_history`. It starts one load when the open id differs from the last one asked for (an open, a switch, or a reopen after close). A send (`send_text_on_account`) or a new Teams Org message (`apply_org_realtime_message`) in that id marks it for one reload on the next tick. A later tick takes the finished load and repaints once, only if the receipts changed. While a load is pending, no second one starts, and the pending load is taken from the provider of its own id.
  - **Contract.** Two new `ChatProvider` methods, as in ticket 07: `begin_background_read_receipts` (default `false`) and `take_background_read_receipts` (default `None`). A provider without a background load is read once on the tick, never per frame. Teams Org reads the consumption horizons on a background worker (`org_chat/org_history.rs`, beside the history load); a snapshot without chatsvc finishes at once. The blocking read moved there too, and `org_chat/mod.rs` shrank from 1266 to 1262 lines.
  - **Other providers.** Teams Personal `read_receipts` returns the «not researched» error at once, without IO. Slack, Matrix, Talk, the plugin bridge and the CDP endpoint keep the default Unsupported. None blocks.
  - **Tests**, each red first:
    - `controller/chats/tests/open_read_receipts.rs`: 30 renders make 0 **ChatProvider** reads (red: 30); opening starts one background load, three ticks give one repaint and the receipts (red: compile, no begin/take/poll); a new Org message in the open **Conversation** starts one new load (red: 1 load, want 2); a send does the same (red: 1, want 2).
    - `xbabel-teams/tests/org_edit_delete_typing_receipts.rs` `org_read_receipts_load_off_the_caller`: Teams Org begins on a worker and the tick takes the horizons (red: begin returned `false`).
  - **UI.** `ui_calendar/chat_thread.rs` still calls `open_read_receipts`, which now reads only **Hub** state. No UI code reaches `read_receipts`.
  - **Left open:** the manual box needs a real Teams Org **Call**; the agent did not start the app.
- 2026-12-11: **Manual, real Teams Org Call**, the same measurement as in [07](07-call-chat-without-network-in-render.md). Chats with an open **Conversation** was part of the run, and draw p50 stayed at 5.8–7.7 ms in every 20 s bucket of the **Call**, against 100–190 ms before. The buckets do not separate Chats from Calls, so the Chats figure is not measured on its own.
