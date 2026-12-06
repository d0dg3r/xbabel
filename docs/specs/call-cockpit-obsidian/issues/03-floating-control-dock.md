# 03: Obsidian-Glass Floating Control Dock

**What to build:** Move all active **Call** media controls from the old text-only session toolbar (`Audio · Auto`, `Camera off`, `System default camera`, `Stop sharing`) into an Obsidian-glass floating control dock anchored bottom-center inside the media stage in `crates/xbabel-app/src/ui_call_cockpit.rs`:
- **Mic + Audio split-button:** Primary click toggles mute (`mic` / `mic-off`, muted state in subtle rose tint); adjacent chevron opens the existing Audio/Noise-Suppression (`Auto / Low / Off`, Microphone, Speaker, Refresh) popover anchored above the dock.
- **Camera + Picker split-button:** Primary click toggles camera (`video` / `video-off`); adjacent chevron opens the existing camera-picker popover anchored above the dock.
- **Screen-Share button:** `monitor-up` icon with live Champagne indicator dot when sharing; toggles share picker or stops active share.
- **Divider + Hang-up button:** 1px hairline separator followed by a red `phone-off` button.
- Always subtly visible (Obsidian glass surface, full opacity on hover), never hiding mute/share state.

**Blocked by:** 01, 02

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_call_cockpit.rs`, `crates/xbabel-app/src/surface.rs`

- [ ] `crates/xbabel-app/src/ui_call_cockpit.rs` renders the floating control dock bottom-center inside `#call-media-stage` and removes the legacy text-only session toolbar controls.
- [ ] Hub-seam tests verify mute, audio-popover, camera toggle, camera-picker, screen-share toggle, and hang-up wiring remain connected to `HubController` through the dock actions and popovers.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
