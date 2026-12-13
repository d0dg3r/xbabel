# 01: Send through the action pair and show a PendingMessage

**What to build:** Enter in the composer returns at once. The composer empties and the message shows in the open **Conversation** as a **PendingMessage** marked as sending. The **Hub** starts the send through the new action pair on the `ChatProvider` contract (ADR-0038) and takes the finished action later. On success the **PendingMessage** becomes the **Provider**'s line under the server message id; on failure it stays, marked as not sent, with its text. Sends to one **Conversation** start in the order written and run one after another; a failed send does not stop the next. The **Hub** no longer sends «stopped typing» after a send. The chat in a running **Call** and the **TranscriptConsent** request send the same way. A **Provider** whose action pair answers «not started» keeps today's blocking send until ticket 10.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-app/src/controller/chats/open_send.rs`, `crates/xbabel-app/src/controller/chats/mod.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_call_cockpit/widgets.rs`, `crates/xbabel-app/src/controller/catalog/conversation_view.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/controller/chats/tests/`

**Status:** ready-for-agent

- [ ] **Provider contract** (`xbabel-core`): `ChatProvider` has one start-action method taking an action from the closed list of the spec and returning a ticket, and one take-finished-actions method returning tickets with results; a send result carries the server message id. Both default to «not started» / empty. No `Send`/`Sync` bound is added.
- [ ] **Hub**: with a holding fake **Provider**, `send_open_text` returns without calling the fake's blocking `send_text`, and the open **Conversation** shows the **PendingMessage** marked as sending.
- [ ] **Hub**: releasing the fake's send with a server id replaces the **PendingMessage** by a confirmed line under that id; releasing it with an error marks it as not sent and keeps its text.
- [ ] **Hub**: three quick sends start in order, the second only after the first finished; a failed first send still lets the second and third go out.
- [ ] **Hub**: a live copy from the user with an unknown id that arrives before the send result is matched to the oldest sending **PendingMessage** with the same body; one line remains after the result lands. No body match once nothing is sending.
- [ ] **Hub**: local ids come from a counter that never repeats in the run; after a reload of the open **Conversation**, a new send never takes the id of an earlier line (audit A29).
- [ ] **Hub UI** (`ui_calendar/chat_thread.rs`, `main.rs`): Enter empties the composer at once and no longer calls `set_open_typing(false)`; the sending and not-sent marks come from the catalog (`conversation_view.rs`) and render on the line.
- [ ] **Hub**: `send_call_chat_text` and the **TranscriptConsent** request go through the same path; `ui_call_cockpit/widgets.rs` empties the **Call** chat composer at once.
- [ ] `main.rs` (frozen) ends shorter than before.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
