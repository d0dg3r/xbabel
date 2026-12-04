# 06: Obsidian Craft Pass Across Today, Calendar, Calls, Drafts, and Settings

**What to build:** Bring the remaining five **Hub** sections onto the exact same **Obsidian Craft** elevation, hairline border, typography, and Lucide icon system so every section inside the inset `#111419` workspace feels like one cohesive product:
- **Today:** Executive briefing hero, `#14181F` surface cards, source-colored agenda bars, focus unread inbox, and inline **DraftProposal** preview.
- **Calendar:** `#14181F` mini-month + **CalendarSource** sidebar, hairline week grid, desaturated source-tinted event cards with 3px left bar, and Champagne Gold current-time line.
- **Calls:** Obsidian idle dialer/speed-dial/history side column (`#14181F`) and cinema-dark live **Call** cockpit stage with high-opacity floating dock.
- **Drafts & Settings:** Unified `#14181F` / `#191E27` master-detail panels, Obsidian switches with Champagne active states, and clean typography hierarchy.

**Blocked by:** 01, 02

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/ui_call_cockpit.rs`, `crates/xbabel-app/src/ui_drafts.rs`, `crates/xbabel-app/src/ui_settings.rs`, `crates/xbabel-app/src/surface.rs`

- [ ] **Today**, Calendar, **Calls**, Drafts, and **Settings** consume only Obsidian Craft roles from `surface.rs` (zero remaining `#091024`, `#16244C`, or `#F5C542` literals in `crates/xbabel-app/src/`).
- [ ] Calendar preserves per-**CalendarSource** colors (desaturated fill + 3px left bar) and paints the current-time line in Champagne Gold (`#D4A84B`).
- [ ] **Settings** toggles, account cards, and section navigation use Obsidian Craft elevation and hairline borders without altering **Settings** studio structure or persistence.
- [ ] **Calls** idle view and live cockpit consume Obsidian Craft tokens while keeping existing widget placement and calling behavior intact.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
