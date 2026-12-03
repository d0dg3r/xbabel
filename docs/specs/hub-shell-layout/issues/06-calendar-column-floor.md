# 06: Phase 2 — Kalender Spalten-Floor

**What to build:** The Calendar grid gains a minimum column readability floor from the `surface` geometry contract so week/month columns do not collapse into unreadable skinny strips on narrow-but-legal windows. This does not redesign the calendar grid, event editing, or inspector behaviour — only the column floor token and its consumption.

**Blocked by:** 01 · Geometry-Vertrag auf surface

**Status:** ready-for-agent

- [ ] `surface` exposes a Calendar column minimum-width (readability floor) token as part of the shell geometry contract.
- [ ] Hub Calendar grid columns honour that floor (no unreadable collapse within the minimum window).
- [ ] Calendar event editing, **UnifiedEvent** inspector behaviour, and ADR-0017 finish roles are unchanged.
- [ ] Headless tests at the `surface` seam cover the column-floor token; Calendar wiring consumes it and is not a second geometry seam.
