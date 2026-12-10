# 06: The rule names process starts; acceptance with real Teams Accounts

**What to build:** `CODING_STANDARDS.md` «No waiting on the UI side» names process starts that wait for readiness and sleep-based polling as examples. `docs/agents/frame-budget.md` records how to measure the time from process start to the first frame. The acceptance run happens by hand with real Teams Org and Teams Personal **Account**s, because it needs live **Session**s.

**Blocked by:** 02, 03, 04, 05

**Status:** ready-for-human

**Touches:** `CODING_STANDARDS.md`, `docs/agents/frame-budget.md`, `scripts/dev/first-frame.sh`

- [x] `CODING_STANDARDS.md` names a process start that waits for readiness and sleep-based polling on the UI side as a Standards fail.
- [x] `docs/agents/frame-budget.md` describes the start-to-first-frame measurement.
- [x] Measured by hand: time from process start to first frame with at least two Teams **Account**s, before (main before 02) and after; both numbers recorded in this ticket.
- [ ] Measured by hand: `scripts/dev/frame-budget.sh` while a Teams Org **Call** starts and ends reports no gap over 100 ms.
- [ ] Recorded: how long a real Teams profile takes to report its page target, and how long the orphan wait takes after a restart (open questions from the spec).

## Measurements

### Start to first frame (2026-12-10)

Two Teams **Account**s (Org and Personal). Measured with `scripts/dev/first-frame.sh`: wall time from launching `xbabel-app` with `XBABEL_FRAME_PROBE=3` until its first `xbabel-frame-probe` line on stderr, against the real config, three runs each, the app and its Teams Chromium stopped between runs.

| Build | Run 1 | Run 2 | Run 3 |
|---|---|---|---|
| before: `90a8abc37` (main before 02) | 1292 ms | 1691 ms | 1395 ms |
| after: `cd423bd6a` (`feat/teams-session-start-off-the-ui`) | 311 ms | 311 ms | 312 ms |

A separate earlier run of the before build took 6567 ms; its cause was not determined.
