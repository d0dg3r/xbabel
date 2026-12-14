# 10: Guardrail, and the blocking fallback goes

**What to build:** Every chat **Provider** now answers the action pair and the background history load (Teams natively, the rest through the wrapper), so the **Hub** drops its blocking fallback for send, open, mark read and the other actions. `scripts/check-agent-guardrails.sh` fails when a file under the **HubController** or a `ui_*.rs` file calls a blocking chat method of a **Provider** directly. `CODING_STANDARDS.md` names the action pair and the wrapper as prior art under «No waiting on the UI side».

**Blocked by:** 01, 02, 03, 04, 05, 06, 07, 08, 09

**Touches:** `scripts/check-agent-guardrails.sh`, `CODING_STANDARDS.md`, `crates/xbabel-app/src/controller/chats/open_send.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/controller/chats/conversation_actions.rs`

**Status:** done

- [x] **Hub**: `send_open_text`, opening a **Conversation** or **Channel**, mark read and the actions of ticket 09 have no blocking branch left; a fake that answers «not started» gets an unsupported notice instead of a blocking call.
- [x] Guardrail: the script fails on a planted direct call to `send_text`, `mark_read`, `set_typing`, `edit_message`, `soft_delete_message`, `undo_delete_message`, `add_reaction`, `remove_reaction`, `send_gif`, `invoke_card_action`, `send_reply`, `send_mention`, `create_scheduled_message`, `cancel_scheduled_message`, `open_stream`, `latest_messages` or `older_messages` in a controller or `ui_*.rs` file, and passes on the action dispatcher, the wrapper and tests.
- [x] `CODING_STANDARDS.md` «No waiting on the UI side» names the action pair and the wrapper as prior art.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Notes

- A **Provider** that answers «not started» (today: Teams Personal without a live page): a send shows as a not-sent **PendingMessage** with Retry and Discard; opening a **Conversation** or **Channel** shows could not load with Retry; mark read is skipped like a gated one; edit, delete, undo delete, reaction, GIF, card action and cancel **ScheduledMessage** set the chat notice «nicht unterstützt: …», as a background failure does.
- A reload asked while a load of the same **Conversation** runs starts once that load lands, so the later one wins (review finding from 09).
- A send confirmed without a server id (the wrapper's blocking send) marks read receipts stale again (review finding from 07).
- The in-call chat no longer reads latest messages on the tick for a **Provider** without the background load; `load_older_open_lines` (test-only, older messages on the caller) and `set_open_typing` (test-only) are gone. Loading older messages returns with wave 5 on the action pair.
- Guardrail: `scripts/lib/chat-blocking-calls.sh`, allowlist `scripts/guard-allowlists/chat-blocking-calls.txt` (the wrapper, the dev screenshot fixtures), test `scripts/test-guardrail-chat-blocking-calls.sh`.
- Hub tests whose fakes answered on the caller now go through `controller/tests/instant_pair.rs`, which gives a fake the pair and the background load and finishes at once.
