# 08: Wake the window when a result is ready

**What to build:** When a finished action, a history load or a wrapper read is ready, the worker or the Teams slot wakes the **Hub** window through the channel that carries live Teams events. The **Hub** takes finished results at once and repaints. The one-second tick still takes results, as a fallback.

**Blocked by:** 04, 05, 07

**Touches:** `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-app/src/controller/chats/chat_providers.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-teams/src/org_chat/org_actions.rs`, `crates/xbabel-teams/src/personal_chat/actions.rs`, `crates/xbabel-app/src/controller/chats/blocking_provider_worker.rs`, `crates/xbabel-app/src/controller/chats/tests/`

**Status:** ready-for-agent

- [ ] **Provider contract** (`xbabel-core`): a **Provider** can be handed a waker when it attaches; the default ignores it.
- [ ] **Hub**: with a holding fake **Provider**, releasing a send sends one wake event; applying it confirms the **PendingMessage** without a tick.
- [ ] **Hub**: releasing a history load and applying the wake event shows the lines without a tick.
- [ ] **Wrapper seam**: a finished read or action on the worker calls the waker once.
- [ ] **Teams Org Provider** and **Teams Personal Provider**: a finished action calls the waker.
- [ ] **Hub**: without any wake, the tick still takes the result (fallback).
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
