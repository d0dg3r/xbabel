# 04: Agent skill for briefing and take-after-yes

**What to build:** An agent skill tells a fresh session how to run the inventory, refine the briefing (take, adapt, or skip, with a reason), and stop. Cherry-pick, ledger `pending` rows, draft pull request, quality gate, and the `Upstream: <sha>` trailer happen only after the maintainer says yes. The skill names the adaptation rule and the name-ban guardrail.

**Blocked by:** 03 Briefing in XDG state, ledger stays put.

**Touches:** `.agents/skills/upstream-daily-sync/SKILL.md`, `docs/skills.md`, `vendor/teams-engine/README.md`

**Status:** done

- [x] The skill file exists and its steps end the daily run at the briefing, with cherry-pick named only after a yes.
- [x] The skill names the adaptation rule: Hub tests and recorded live findings win, otherwise upstream.
- [x] The vendor README sync section points at the inventory command and the daily briefing, and still says cherry-pick, not automirror.
- [x] `docs/skills.md` lists the skill for the daily upstream briefing.
- [x] Headless check: the skill file and the README section contain those sentences. Guardrails stay green (banned upstream product name absent outside the allowlist).
