# 09: Edit, delete, reaction and the other actions through the pair

**What to build:** The **Hub** methods for edit, delete, undo delete, add and remove reaction, GIF, card action, reply, mention and create/cancel **ScheduledMessage** start their action through the action pair and return at once. After success the open **Conversation** reloads through the background latest-messages load from ticket 03, never through a blocking stream open. A failure sets the chat notice as today. These methods still have no buttons (audit wave 5).

**Blocked by:** 01, 03

**Touches:** `crates/xbabel-app/src/controller/chats/conversation_actions.rs`, `crates/xbabel-app/src/controller/chats/tests/`

**Status:** ready-for-agent

- [ ] **Hub**: with a holding fake **Provider**, each of `edit_open_message`, `soft_delete_open_message`, `undo_delete_open_message`, `add_open_reaction`, `send_open_gif`, `invoke_open_card_action` and `cancel_scheduled_message` returns without calling the fake's blocking method.
- [ ] **Hub**: releasing a successful action starts one background reload of the open **Conversation**; `refresh_open_thread_lines` no longer calls `open_stream`.
- [ ] **Hub**: releasing a failed action sets the chat notice with today's text.
- [ ] **Hub**: a finished action for a **Conversation** that is no longer open reloads nothing on screen.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
