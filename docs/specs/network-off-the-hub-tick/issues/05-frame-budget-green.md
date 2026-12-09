# 05: The frame budget is green with a live Teams Org Account

**What to build:** Nothing new. Prove the spec on the running **Hub**: with a live Teams Org **Account**, `scripts/dev/frame-budget.sh 3 3` reports no gap over 100 ms. If a gap remains, attribute it (see `docs/agents/frame-budget.md`) and cut a follow-up ticket instead of closing this one.

**Blocked by:** 01, 02, 03, 04, 06

**Touches:** none

**Status:** ready-for-agent

- [ ] `scripts/dev/frame-budget.sh 3 3` with a live Teams Org **Account** prints GREEN: draw p95 within 16 ms and zero gaps over 100 ms. The output line is quoted under `## Comments`.
