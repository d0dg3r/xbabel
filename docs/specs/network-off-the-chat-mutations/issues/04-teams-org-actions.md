# 04: Teams Org implements the action pair natively

**What to build:** The Teams Org **Provider** answers every action of the closed list by starting it on the tokio runtime it already holds and putting the result into a finished-actions slot, the way its history load does. A send returns the server message id from the post answer. The quote reply stops sending the fixed client message id «1» and uses a fresh one, as the engine's own send does. The Org **Provider**'s existing background reads stay unchanged.

**Blocked by:** 01

**Touches:** `crates/xbabel-teams/src/org_chat/mod.rs`, `crates/xbabel-teams/src/org_chat/org_actions.rs` (new), `crates/xbabel-teams/src/org_chat/org_message_io.rs`, `crates/xbabel-teams/tests/`

**Status:** ready-for-agent

- [ ] **Teams Org Provider** (`xbabel-teams`): against a recorded chatsvc post answer, a started send is not finished before the answer and then yields the server message id as its result.
- [ ] **Teams Org Provider**: mark read, edit, delete, undo delete, add and remove reaction, GIF, card action, reply, mention and create/cancel **ScheduledMessage** each start without blocking the caller and finish with the result of today's blocking method.
- [ ] **Teams Org Provider**: a refused post yields an error result, not a panic, and the slot keeps other finished actions.
- [ ] **Teams Org Provider**: the quote reply's post body carries a client message id that is not «1» and differs between two replies.
- [ ] **Teams Org Provider**: the background history load and the read-receipt load behave as before (existing tests stay green).
- [ ] `org_chat/mod.rs` (frozen) ends shorter than before; the action code lives in `org_chat/org_actions.rs`.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
