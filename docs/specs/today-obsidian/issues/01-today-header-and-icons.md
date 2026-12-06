# 01: Today Icons & Executive Day Header

**What to build:**
- Add `check.svg`, `arrow-left.svg`, `external-link.svg`, and `plus.svg` under `assets/icons/lucide/` (matching existing `viewBox="0 0 24 24"`, `stroke="currentColor"`, `stroke-width="1.5"`) and register `LucideIcon::Check`, `LucideIcon::ArrowLeft`, `LucideIcon::ExternalLink`, and `LucideIcon::Plus` in `crates/xbabel-app/src/surface.rs`.
- Expose localized Today day-header view data on `HubController` in `crates/xbabel-app/src/controller/today.rs` (formatted local date string in Swiss German / English, agenda count, total unread count, and `+ Termin` / `+ Event` label).
- Upgrade `render_today` in `crates/xbabel-app/src/ui_calendar.rs` to render the Executive Day Header (title + date on the left; summary chips + Champagne-tint `+ Termin` / `+ Event` button opening the existing **Calendar** editor on the right) inside the centered Variante-A container.

**Blocked by:** none

**Status:** ready-for-agent

**Touches:** `assets/icons/lucide/`, `crates/xbabel-app/src/surface.rs`, `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/ui_calendar.rs`

- [ ] `LucideIcon::Check`, `LucideIcon::ArrowLeft`, `LucideIcon::ExternalLink`, and `LucideIcon::Plus` exist in `crates/xbabel-app/src/surface.rs` backed by valid SVGs in `assets/icons/lucide/`, verified by a unit test.
- [ ] A Hub-seam test verifies the formatted Today header summary (localized date, meeting count, total unread count) on `HubController`, and `crates/xbabel-app/src/ui_calendar.rs` wires the header and `+ Termin` / `+ Event` quick action to the existing **Calendar** editor.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
