# 06: Acceptance and close

**What to build:** Prove the budget under **Call** load and with real **Call**s, then close the spec. See [spec](../spec.md).

**Blocked by:** 03, 04, 05

**Touches:** `docs/specs/call-frame-budget/spec.md`, `docs/FEATURES.md`

**Status:** ready-for-agent

- [ ] `frame-budget.sh --call 3 3` is green in every **HubSection** (draw p95 ≤ 16 ms, no stall over 100 ms); output and `/proc/loadavg` quoted under `## Comments`.
- [ ] One release build run under `--call` is quoted, without its own target.
- [ ] **Manual:** the owner measures `frame-budget.sh` during a real Teams Org **Call** and a real Jitsi **Call**; lines quoted under `## Comments` with date.
- [ ] Spec status closed; the FEATURES line is ticked and loses its note about the 107 ms measurement.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
