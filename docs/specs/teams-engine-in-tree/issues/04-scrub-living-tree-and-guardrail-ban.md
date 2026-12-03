# 04: Scrub living tree and guardrail ban

**What to build:** The working tree (code, comments, living specs, agent steering) no longer contains the old external project name strings. `check-agent-guardrails` fails when those strings reappear outside the allowlist (superseding ADR, Teams Engine NOTICE, vendor README for cherry-pick notes). Living docs that still describe sibling path pins speak in-tree Teams Engine language. Git history is not rewritten.

**Blocked by:** 03 (Provider facade `teams_engine`)

**Status:** ready-for-agent

- [ ] Provider / docs: Living tree scrub removes banned name strings outside the allowlist; vendor README documents manual cherry-pick + import SHA without treating the old name as a product brand in Hub code.
- [ ] Guardrail: Introducing a banned string outside the allowlist fails `check-agent-guardrails`.
- [ ] Headless verification at the guardrail seam (and doc/Provider scrub checks) each checkbox names.
