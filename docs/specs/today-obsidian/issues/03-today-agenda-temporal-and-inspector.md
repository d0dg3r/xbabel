# 03: Today Temporal Agenda & Inline Inspector

**What to build:** Upgrade the **Today** agenda list and inline inspector (`render_today_agenda`, `render_today_inspector` in `crates/xbabel-app/src/ui_calendar.rs`, and `TodayAgendaRow` in `crates/xbabel-app/src/controller/today.rs`):
- Add a temporal status (`Past`, `Now`, `Upcoming`) and optional meeting platform label to `TodayAgendaRow`.
- Render the Agenda inside a `#14181F` (`Panel`) card with header (`LucideIcon::Calendar`, localized title, muted count pill) and `#191E27` (`Elevated`) clickable rows with hover highlight:
  - `Past` rows dimmed (still clickable for inspector/RSVP)
  - `Now` rows accented with Champagne border/wash and `Jetzt` / `Now` pill
  - Joinable rows showing a compact platform/video pill (`LucideIcon::Video`)
- Render a calm centered icon empty state (`LucideIcon::Calendar`) when the day has no events.
- Polish `render_today_inspector` with an Obsidian elevated card, `LucideIcon::ArrowLeft` back button, segmented RSVP buttons, and Champagne Join button.

**Blocked by:** 01, 02

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/surface.rs`

- [ ] Hub-seam tests verify `TodayAgendaRow` temporal classification (`Past`, `Now`, `Upcoming`) and meeting-platform detection against the reference timestamp.
- [ ] `crates/xbabel-app/src/ui_calendar.rs` renders the Obsidian agenda panel, temporal row styling, centered icon empty state, and polished inline inspector with `LucideIcon::ArrowLeft`.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
