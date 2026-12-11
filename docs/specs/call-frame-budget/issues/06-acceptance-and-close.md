# 06: Acceptance and close

**What to build:** Prove the budget under **Call** load and with real **Call**s, then close the spec. See [spec](../spec.md).

**Blocked by:** 02, 07, 08, 10 (03, 04 and 05 are `wontfix`)

**Touches:** `docs/specs/call-frame-budget/spec.md`, `docs/FEATURES.md`

**Status:** ready-for-agent

- [x] `frame-budget.sh --call 3 3` is green in every **HubSection** (draw p95 ≤ 16 ms, no stall over 100 ms); output and `/proc/loadavg` quoted under `## Comments`.
- [x] One release build run under `--call` is quoted, without its own target.
- [ ] **Manual:** the owner measures `frame-budget.sh` during a real Teams Org **Call** and a real Jitsi **Call**; lines quoted under `## Comments` with date.
- [ ] Spec status closed; the FEATURES line is ticked and loses its note about the 107 ms measurement.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- 2026-12-11: 03, 04 and 05 closed as `wontfix` (the cost was the network reads in render, fixed in 07 and 08), so this ticket now waits on 02, 07 and 08 instead.
- 2026-12-11: `frame-budget.sh --call 3 3` after [10](10-widget-body-without-content-measure.md): every **HubSection** at draw p95 ≤ 10.5 ms (Calls 9.7 ms), gap max 77.6 ms, so no stall over 100 ms. Output and `/proc/loadavg` are quoted in 10. Still open: the owner's measurement in a real Teams Org and a real Jitsi **Call**, and the close.
- 2026-12-11: **Release build** (`cargo build --release -p xbabel-app --features screenshot-fixtures` at 020ab468f, `FRAME_BIN` set to it), `frame-budget.sh --call 3 3`, `xbabel-call-load connected streams=4`. `/proc/loadavg` before `10.53 15.82 14.11` (right after the release link), after `4.72 12.65 13.14`:

  ```
  section    frames  draw p50  draw p95  draw max  gap p95  gap max
  Today         959      3.0       6.6      21.4      6.5     24.2
  Calendar     1207      2.8       6.0      21.6      7.2     23.7
  Chats        1293      1.6       2.7      21.2      5.9     12.2
  Groups       1293      1.4       2.4       4.2      6.1     13.0
  Channels     1285      1.3       3.3      13.0      6.2     12.7
  Personen     1291      1.0       2.0       3.0      6.4     12.6
  Calls        1042      3.2       7.6      18.0      8.2     13.3
  Drafts       1289      0.9       1.4       2.4      6.3     12.9
  Settings      932      4.9       8.0      14.6      9.3     97.6
  all         10591      1.8       6.0      21.6      7.2     97.6
  GREEN: draw p95 6.0 ms (budget 16 ms), 0 stalls over 100 ms outside drawing
  ```
