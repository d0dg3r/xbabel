# 02: Settings draws within the frame budget

**What to build:** **Settings** costs about 18 ms per frame to draw (p50), against 2–5 ms in every other section. Attribute the cost first (`docs/agents/frame-budget.md`: probe the **Settings** render path, or profile it), quote the attribution under `## Comments`, then fix what it names. If the attribution points at GPUI itself rather than **Hub** code, stop and report.

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/ui_settings/` (narrowed by the attribution)

**Status:** ready-for-agent

- [ ] The attribution (which part of the **Settings** render costs what) is quoted under `## Comments`.
- [ ] `scripts/dev/frame-budget.sh 3 3` shows **Settings** draw p95 within 16 ms; the output line is quoted under `## Comments`.
- [ ] **Settings** shows the same **Account**s, sources and controls as before.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
