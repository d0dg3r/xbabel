# 06: The rule names process starts; acceptance with real Teams Accounts

**What to build:** `CODING_STANDARDS.md` «No waiting on the UI side» names process starts that wait for readiness and sleep-based polling as examples. `docs/agents/frame-budget.md` records how to measure the time from process start to the first frame. The acceptance run happens by hand with real Teams Org and Teams Personal **Account**s, because it needs live **Session**s.

**Blocked by:** 02, 03, 04, 05

**Status:** ready-for-human

**Touches:** `CODING_STANDARDS.md`, `docs/agents/frame-budget.md`

- [ ] `CODING_STANDARDS.md` names a process start that waits for readiness and sleep-based polling on the UI side as a Standards fail.
- [ ] `docs/agents/frame-budget.md` describes the start-to-first-frame measurement.
- [ ] Measured by hand: time from process start to first frame with at least two Teams **Account**s, before (main before 02) and after; both numbers recorded in this ticket.
- [ ] Measured by hand: `scripts/dev/frame-budget.sh` while a Teams Org **Call** starts and ends reports no gap over 100 ms.
- [ ] Recorded: how long a real Teams profile takes to report its page target, and how long the orphan wait takes after a restart (open questions from the spec).
