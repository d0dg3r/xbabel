# 05: The frame budget is green from the first second

**What to build:** Write the rule in `CODING_STANDARDS.md`: no network call, Teams **Session** page read or OS keyring read on the UI side of the **Hub**, neither on the tick nor in a callback; the **HubController** starts background work and applies finished results. Then prove the spec on the running **Hub**. If a gap remains, attribute it (see `docs/agents/frame-budget.md`) and cut a follow-up ticket instead of closing this one.

**Blocked by:** 01, 02, 03, 04

**Touches:** `CODING_STANDARDS.md`

**Status:** ready-for-agent

- [ ] `CODING_STANDARDS.md` states the rule.
- [ ] `scripts/dev/frame-budget.sh 3 3` with a live Teams Org **Account** and at least one enabled mail or address book source prints GREEN: draw p95 within 16 ms and zero gaps over 100 ms, the first ten seconds included. The output line is quoted under `## Comments`.
- [ ] A second run with one click on «Jetzt synchronisieren» while it measures prints GREEN. The output line is quoted under `## Comments`.
