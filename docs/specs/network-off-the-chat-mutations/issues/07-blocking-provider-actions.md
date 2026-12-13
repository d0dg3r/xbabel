# 07: Wrapper: action queue

**What to build:** The wrapper from ticket 06 answers the action pair from ticket 01 by running the **Provider**'s blocking methods on its worker. Queued actions go ahead of queued reads; a running call is never interrupted. Sends to one **Conversation** keep their order. A blocking **Provider** that returns no server message id yields a send result without one, and the **Hub** keeps the confirmed line under its local id.

**Blocked by:** 01, 06

**Touches:** `crates/xbabel-app/src/controller/chats/blocking_provider_worker.rs`, `crates/xbabel-app/src/controller/chats/open_send.rs`, `crates/xbabel-app/src/controller/chats/tests/`

**Status:** ready-for-agent

- [ ] **Wrapper seam**: a send queued behind a pending list refresh and a history read runs right after the call that is running, before the queued reads.
- [ ] **Wrapper seam**: three sends to one **Conversation** run in order; a failing first one yields an error result and the others still run.
- [ ] **Wrapper seam**: every action of the closed list maps to the matching blocking method; an unsupported one finishes with its unsupported error.
- [ ] **Hub**: a send on a wrapped **Provider** that answers without a server id leaves one confirmed line, never a sending one.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
