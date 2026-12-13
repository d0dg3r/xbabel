# 03: Open a Conversation or Channel without waiting

**What to build:** A click on a **Conversation** or a **Channel** returns at once. The open view shows the lines the **Hub** already holds with a loading mark, and starts the background load of the latest messages. The lines appear when the result is taken. Marking read starts as an action through the action pair and is not waited for; a failed mark read is logged only. A late history result for a **Conversation** that is no longer open updates the **Hub**'s lines for it and leaves the screen alone. A failed history load shows, in place of the loading mark, that it could not load, with Retry. A **Provider** without the background load or the action pair keeps today's blocking path until ticket 10.

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/controller/chats/open_send.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/controller/catalog/conversation_view.rs`, `crates/xbabel-app/src/controller/chats/tests/`

**Status:** ready-for-agent

- [ ] **Hub**: with a holding fake **Provider**, `open_account_conversation` returns without calling the fake's `open_stream`, `latest_messages` or `mark_read`; the open view shows the held lines and the loading mark.
- [ ] **Hub**: releasing the history load replaces the loading mark with the lines.
- [ ] **Hub**: open **Conversation** A, then B; releasing A's history keeps B on screen, and opening A again shows A's loaded lines at once.
- [ ] **Hub**: a failed history load shows the could-not-load text with Retry; Retry starts one new load.
- [ ] **Hub**: opening a **Channel** (`open_channel`) follows the same rules.
- [ ] **Hub**: mark read starts as an action; a failed mark read changes nothing the user sees.
- [ ] **Hub UI** (`ui_calendar/chat_thread.rs`): the loading mark, the could-not-load text and Retry render from the catalog and Retry calls the **HubController**.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
