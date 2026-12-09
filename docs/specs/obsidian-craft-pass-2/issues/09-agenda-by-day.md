# 09: Agenda grouped by day

**What to build:** The agenda view lists **UnifiedEvent**s under one localized date heading per day («Mittwoch, 9. Dezember» / «Wednesday, December 9»). Rows drop «| Sources: n». The join action becomes an icon button carrying the meeting platform logo, with «Beitreten» / «Join» as tooltip.

**Blocked by:** 08

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_calendar/center.rs` or the agenda sibling it hands off to, the calendar controller and its catalog sibling

- [ ] **Hub** (agenda): **UnifiedEvent**s grouped by local day in time order, each group with a localized date heading.
- [ ] **Hub** (agenda row): no source count; the join action names the meeting platform.
- [ ] The agenda renders the date headings and the join icon button with tooltip.
- [ ] The allowlist rows of ticket 02 for the agenda are removed.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
