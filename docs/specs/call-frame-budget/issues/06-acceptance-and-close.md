# 06: Acceptance and close

**What to build:** Prove the budget under **Call** load and with real **Call**s, then close the spec. See [spec](../spec.md).

**Blocked by:** 02, 07, 08, 10 (03, 04 and 05 are `wontfix`)

**Touches:** `docs/specs/call-frame-budget/spec.md`, `docs/FEATURES.md`

**Status:** ready-for-agent

- [x] `frame-budget.sh --call 3 3` is green in every **HubSection** (draw p95 ≤ 16 ms, no stall over 100 ms); output and `/proc/loadavg` quoted under `## Comments`.
- [ ] One release build run under `--call` is quoted, without its own target.
- [ ] **Manual:** the owner measures `frame-budget.sh` during a real Teams Org **Call** and a real Jitsi **Call**; lines quoted under `## Comments` with date.
- [ ] Spec status closed; the FEATURES line is ticked and loses its note about the 107 ms measurement.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- 2026-12-11: 03, 04 and 05 closed as `wontfix` (the cost was the network reads in render, fixed in 07 and 08), so this ticket now waits on 02, 07 and 08 instead.
- 2026-12-11: `frame-budget.sh --call 3 3` after [10](10-widget-body-without-content-measure.md): every **HubSection** at draw p95 ≤ 10.5 ms (Calls 9.7 ms), gap max 77.6 ms, so no stall over 100 ms. Output and `/proc/loadavg` are quoted in 10. Still open: the release build run, the owner's measurement in a real Teams Org and a real Jitsi **Call**, and the close.
