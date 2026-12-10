# 01: Teams Session manager starts as begin / pending / take

**What to build:** The Teams **Session** manager in `xbabel-teams` can start a **Session** without waiting. A begin acquires the profile lock, picks the port and spawns Chromium; clearing earlier Chromium processes of the profile and waiting for the DevTools page target run in the background; a later take returns the finished start. Waiting for the page target goes through a replaceable readiness seam, the way the page reader already is: the real one polls DevTools as today, a test double holds the wait until the test releases it. Outcomes stay as today: a Chromium that exits during the wait releases the profile lock and fails the start; a page target that does not appear within `startup_timeout` while Chromium lives counts as started. The synchronous start stays beside it, so no caller changes in this ticket.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

**Touches:** `crates/xbabel-teams/src/session.rs`, new sibling module in `crates/xbabel-teams/src/` if `session.rs` would pass 1200 lines

- [ ] Provider test (`xbabel-teams` Teams **Session** manager): a begin with held readiness returns at once, the spawner recorded the Chromium command, and a take before release returns nothing.
- [ ] Provider test: after release, a take returns the started **Session** with its port, and the manager reports the **Account** as running in the requested launch mode.
- [ ] Provider test: readiness released while the child has exited → the take returns the start error and the profile lock is free again.
- [ ] Provider test: readiness times out while the child lives → the take returns the **Session** as started.
- [ ] Provider test: the begin never calls the readiness seam and never sleeps; clearing earlier processes of the profile happens in the background part, before the spawn.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
