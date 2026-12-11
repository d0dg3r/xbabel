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

**Status:** ready-for-agent

- [ ] `HubController` test: with an open **Conversation**, calling `open_read_receipts` many times makes no **ChatProvider** call (counting test **ChatProvider**).
- [ ] `HubController` test: opening a **Conversation** starts exactly one background receipt load; the finished load shows in `open_read_receipts` after a tick, with one repaint.
- [ ] `HubController` test: a new message in the open **Conversation** starts one new receipt load.
- [ ] No render-time caller of `read_receipts` is left in UI code.
- [ ] **Manual:** during a real Teams Org **Call** with video, draw p50 in Chats with an open **Conversation** is below 16 ms. Noted under `## Comments` with date.
