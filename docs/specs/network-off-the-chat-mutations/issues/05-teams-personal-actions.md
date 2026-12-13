# 05: Teams Personal implements the action pair and background history natively

**What to build:** The Teams Personal **Provider** answers every action it supports today by starting it on its tokio runtime and putting the result into a finished-actions slot. A send returns the server message id the Personal send already answers with. Personal also gains the background latest-messages load, so opening a Personal **Conversation** no longer waits (ticket 03).

**Blocked by:** 01

**Touches:** `crates/xbabel-teams/src/personal_chat.rs`, `crates/xbabel-teams/src/personal_chat/actions.rs` (new), `crates/xbabel-teams/tests/`

**Status:** ready-for-agent

- [ ] **Teams Personal Provider** (`xbabel-teams`): against a recorded consumer post answer, a started send finishes with the server message id.
- [ ] **Teams Personal Provider**: mark read and every other action Personal supports today start without blocking the caller; an action Personal does not support finishes at once with today's unsupported error.
- [ ] **Teams Personal Provider**: the background latest-messages load starts without blocking, then yields the same lines `latest_messages` returns today.
- [ ] `personal_chat.rs` stays under the 1200-line ceiling; the new code lives in `personal_chat/actions.rs`.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
