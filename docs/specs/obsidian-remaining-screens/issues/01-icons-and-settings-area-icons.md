# 01: Lucide icons and Settings area icons

**What to build:** Add `chevron-left.svg`, `chevron-right.svg`, `bell.svg`, `rss.svg`, `power.svg`, and `refresh-cw.svg` under `assets/icons/lucide/` (same `viewBox`, `stroke="currentColor"`, `stroke-width="1.5"` as the existing set) and register `LucideIcon::ChevronLeft`, `ChevronRight`, `Bell`, `Rss`, `Power`, and `RefreshCw`. `SettingsArea::icon` maps Accounts → `Users`, Devices → `Mic`, Notifications → `Bell`, Startup → `Power`, Sync → `RefreshCw`, NewsFeeds → `Rss`, Hub → `Settings`, Babelfish → `Sparkles`, HubBackup → `FileText`. `ui_settings/mod.rs` leads every area row with that icon and paints a 2px Champagne bar on the active row.

**Blocked by:** none

**Status:** done

**Touches:** `assets/icons/lucide/`, `crates/xbabel-app/src/surface/mod.rs`, `crates/xbabel-app/src/surface/tests/surface_2.rs`, `crates/xbabel-app/src/controller/settings_areas.rs`, `crates/xbabel-app/src/ui_settings/mod.rs`

- [x] **Surface** (`surface`): the six new `LucideIcon`s are in `LucideIcon::all()`, load a 1.5px-stroke SVG, and live under `icons/lucide/`.
- [x] **Hub** (`SettingsArea::icon`): every `SettingsArea` maps to the icon above, and no two areas share one.
- [x] `crates/xbabel-app/src/ui_settings/mod.rs` renders `SettingsArea::icon` in each area row and the Champagne active bar.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
