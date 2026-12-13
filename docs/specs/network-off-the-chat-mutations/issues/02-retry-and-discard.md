# 02: Retry and Discard on a message that was not sent

**What to build:** A **PendingMessage** marked as not sent shows Retry and Discard. Retry starts a new send with the same text, in order behind any send already queued for that **Conversation**. Discard removes the line. The same holds for the chat in a running **Call**.

**Blocked by:** 01, 03 (shares `ui_calendar/chat_thread.rs`)

**Touches:** `crates/xbabel-app/src/controller/chats/open_send.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_call_cockpit/widgets.rs`, `crates/xbabel-app/src/controller/catalog/conversation_view.rs`, `crates/xbabel-app/src/controller/chats/tests/`

**Status:** ready-for-agent

- [ ] **Hub**: Retry on a not-sent **PendingMessage** marks it as sending again and starts one new send with the same text; a success confirms it, a failure marks it not sent again.
- [ ] **Hub**: Discard removes the not-sent **PendingMessage**; the other lines of the **Conversation** stay unchanged.
- [ ] **Hub**: Retry and Discard are offered only on a not-sent **PendingMessage**, never on a sending or a confirmed line.
- [ ] **Hub UI** (`ui_calendar/chat_thread.rs`, `ui_call_cockpit/widgets.rs`): the Retry and Discard controls call the **HubController** methods; their labels come from the catalog.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
