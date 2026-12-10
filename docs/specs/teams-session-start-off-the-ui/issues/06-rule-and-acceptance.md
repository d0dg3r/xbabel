# 06: The rule names process starts; acceptance with real Teams Accounts

**What to build:** `CODING_STANDARDS.md` «No waiting on the UI side» names process starts that wait for readiness and sleep-based polling as examples. `docs/agents/frame-budget.md` records how to measure the time from process start to the first frame. The acceptance run happens by hand with real Teams Org and Teams Personal **Account**s, because it needs live **Session**s.

**Blocked by:** 02, 03, 04, 05

**Status:** done

**Touches:** `CODING_STANDARDS.md`, `docs/agents/frame-budget.md`, `scripts/dev/first-frame.sh`

- [x] `CODING_STANDARDS.md` names a process start that waits for readiness and sleep-based polling on the UI side as a Standards fail.
- [x] `docs/agents/frame-budget.md` describes the start-to-first-frame measurement.
- [x] Measured by hand: time from process start to first frame with at least two Teams **Account**s, before (main before 02) and after; both numbers recorded in this ticket.
- [x] Measured by hand: the frame budget around a visible restart of a Teams Org **Session** (Settings «Teams-Fenster öffnen», then closing the window) reports no gap over 100 ms. Reworded on 2026-12-10: a Teams Org **Call** no longer restarts Chromium, so it does not exercise the start this spec moved (see «Teams Org Call» below).
- [x] Recorded: how long a real Teams profile takes to report its page target, and how long the orphan wait takes after a restart (open questions from the spec).

## Measurements

### Start to first frame (2026-12-10)

Two Teams **Account**s (Org and Personal). Measured with `scripts/dev/first-frame.sh`: wall time from launching `xbabel-app` with `XBABEL_FRAME_PROBE=3` until its first `xbabel-frame-probe` line on stderr, against the real config, three runs each, the app and its Teams Chromium stopped between runs.

| Build | Run 1 | Run 2 | Run 3 |
|---|---|---|---|
| before: `90a8abc37` (main before 02) | 1292 ms | 1691 ms | 1395 ms |
| after: `cd423bd6a` (`feat/teams-session-start-off-the-ui`) | 311 ms | 311 ms | 312 ms |

A separate earlier run of the before build took 6567 ms; its cause was not determined.

### Page target and orphan wait (2026-12-10)

Measured with timing lines added to a throwaway build of `cd423bd6a` (never committed), real Teams Org and Teams Personal profiles.

| Start | Orphan wait | Page target |
|---|---|---|
| Hub open, cold (first run of the day) | none | Personal 601 ms, Org 585 ms |
| Hub open, warm | none | Personal 165 ms, Org 164 ms |
| Hub open, Chromium of the previous run still alive | Org 17 ms, Personal 24 ms | 161 ms each (start total 179 ms and 186 ms) |
| Settings «Teams-Fenster öffnen» for the Org **Account** (headless to visible restart) | none: the stopped Chromium was gone before the begin | 266 ms |

`frame-budget` around that restart (run by hand with `XBABEL_FRAME_PROBE` cycling switched off): draw p95 8.2 ms, no gap over 100 ms, longest gap 44 ms.

### Teams Org Call (2026-12-10)

A Teams Org **Call** placed from the **Hub** did not restart Chromium: the log has no visible start, so the call path no longer goes through the Session start this spec moved. During that **Call** the **Hub** drew each frame in about 107 ms (p50, 5 ms outside the **Call**) and had single gaps of 470, 440, 420 and 370 ms. That cost is drawing during a native **Call** and is outside this spec; it was not compared with the build before 02.

