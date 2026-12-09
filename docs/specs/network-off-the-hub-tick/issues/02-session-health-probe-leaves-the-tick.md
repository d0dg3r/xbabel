# 02: The Session health probe leaves the tick

**What to build:** The 15-second round starts a background health probe per running Teams **Session** through the page reader from ticket 01 and applies the health of the last finished probe. A probe still running when the next round starts is not started again.

**Blocked by:** 01

**Touches:** `crates/xbabel-teams/src/session.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-app/src/ui_stage.rs`, `crates/xbabel-app/src/controller/tests/`

**Status:** ready-for-agent

- [ ] **Hub**: the 15-second round with a fake page reader that holds its probe returns without waiting for it.
- [ ] **Hub**: a **Session** whose probe finishes offline shows as offline after the next round.
- [ ] **Hub**: a probe still running is not started a second time; the reader counts one call.
- [ ] `ui_stage.rs` no longer calls `session_health` on the tick.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
