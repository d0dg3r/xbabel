# 06: Wrapper for blocking Providers: reads leave the tick

**What to build:** When the **Hub** attaches a Slack, Matrix, Nextcloud Talk or IPC plugin **Provider**, it wraps it in one background worker per **Account** that owns the **Provider** (ADR-0038). The worker runs one blocking call at a time from a queue. The cheap reads the **Hub** makes on every tick (**Conversation** list, health, latest lines, list error) answer from the worker's last result: unknown health and a loading list until the first result. A background inbox refresh asked by the **Hub** queues a list refresh and a health check. The background latest-messages load queues a history read. The tick never reaches these servers. The worker is a plain OS worker, not a tokio task (blocking HTTP clients and Matrix's own runtime break inside one).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/chats/blocking_provider_worker.rs` (new), `crates/xbabel-app/src/controller/chats/chat_providers.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/controller/chats/tests/`

**Status:** ready-for-agent

- [ ] **Wrapper seam**: with a fake blocking **Provider** held on a barrier, list, health, latest lines and list error answer without calling the fake; before the first result health is unknown and the list is loading.
- [ ] **Wrapper seam**: a background inbox refresh calls the fake's `conversation_list` and `session_health` on the worker, and the next read returns their results.
- [ ] **Wrapper seam**: the background latest-messages load runs `latest_messages` on the worker and its take returns the lines for that **Conversation**.
- [ ] **Hub**: attaching a Slack, Matrix, Talk or plugin **Provider** through `attach_chat_provider` wraps it; Teams **Provider**s are not wrapped.
- [ ] **Hub**: running ticks with a wrapped counting fake never calls `session_health` or `conversation_list` on the tick; the list shows loading, then the rows once the background refresh is taken.
- [ ] **Hub**: the health badge of a wrapped **Account** shows unknown until the first check answers.
- [ ] Dropping the wrapper (removing the **Account**) ends the worker without blocking the UI side.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
