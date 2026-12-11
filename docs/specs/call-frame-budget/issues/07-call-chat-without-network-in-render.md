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

**Status:** ready-for-agent

- [ ] `HubController` test: with an active **Call** whose **Conversation** is known, calling `call_chat_lines` many times makes no **ChatProvider** call. Use a counting test **ChatProvider**.
- [ ] `HubController` test: when the **Call**'s **Conversation** becomes known, its latest messages are requested exactly once, through the non-blocking load path, and appear in `call_chat_lines` once the load completes.
- [ ] `HubController` test: a live message for the **Call**'s **Conversation** appears in `call_chat_lines` without a new fetch.
- [ ] No render-time caller of `open_stream`, `latest_messages` or `older_messages` is left in UI code. Each remaining caller is named under `## Comments` with why it is not per frame.
- [ ] `./scripts/dev/frame-budget.sh --call 3 3` stays inside the budget, as in ticket 01.
- [ ] **Manual:** during a real Teams Org **Call** with video, draw p50 in Calls is below 16 ms (it was 105–190 ms). Measured with `ZED_MEASUREMENTS` and noted under `## Comments` with date.
