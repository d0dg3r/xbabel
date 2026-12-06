# 01: Call Cockpit Lucide & Mini-Dock SVG Icons

**What to build:** Add the Lucide SVG assets and schematic 16×16 mini-dock slot SVGs required by the redesigned **Call** cockpit and expose them through the icon enum in `crates/xbabel-app/src/surface.rs` via `include_str!`:
- Media & call controls: `mic-off.svg`, `video-off.svg`, `monitor-up.svg`, `phone-off.svg`, `chevron-up.svg`, `chevron-down.svg`
- Header & companion actions: `signal.svg`, `user-plus.svg`, `mail.svg`, `rotate-ccw.svg`, `grip-vertical.svg`, `clock.svg`, `calendar-plus.svg`, `send.svg`
- Schematic slot icons: `dock-bottom.svg`, `dock-right-top.svg`, `dock-right-bottom.svg`

**Blocked by:** none

**Status:** ready-for-agent

**Touches:** `assets/icons/lucide/`, `crates/xbabel-app/src/surface.rs`

- [ ] All listed SVG files exist under `assets/icons/lucide/` with valid `viewBox` and `stroke="currentColor"` / `fill="currentColor"` styling compatible with GPUI `svg()`.
- [ ] Every new icon is registered in `crates/xbabel-app/src/surface.rs` (both path and embedded `include_str!`) and covered by a unit test asserting non-empty SVG markup for each variant.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
