# 02: Today Four-State Obsidian Hero Slot

**What to build:** Upgrade the **Today** hero slot (`render_today_slot` in `crates/xbabel-app/src/ui_calendar.rs` and its view-model helpers in `crates/xbabel-app/src/controller/today.rs` / `crates/xbabel-app/src/surface.rs`) so all four states are visually distinct and icon-driven:
- **Next / running meeting:** Elevated Obsidian hero card with Champagne border/wash, relative time badge (`in X Min.` / `Läuft · noch X Min.` in German, localized in English), platform badge with `LucideIcon::Video`, and solid Champagne `Beitreten` / `Join` CTA.
- **Live Call:** Emerald live border/wash, pulsing dot + live status pill, and Lucide icon controls (`Mic` / `MicOff`, return to **Call**, red `PhoneOff` hang up).
- **Active MeetingStage:** Emerald live pill, platform badge, and red Leave button.
- **Empty (`Nichts zum Beitreten`):** Compact single-row (~44px) calm Obsidian status bar with `LucideIcon::Check` instead of a tall empty 88px card.

**Blocked by:** 01

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/surface.rs`

- [ ] Hub-seam tests verify the hero slot countdown/running relative time formatting and empty/live-call/stage state selection on `HubController`.
- [ ] `crates/xbabel-app/src/ui_calendar.rs` renders all four Obsidian hero slot states with Lucide icons (`Video`, `Clock`, `Mic`, `MicOff`, `PhoneOff`, `Check`) and a compact empty row height.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
