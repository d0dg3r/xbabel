# 04: Stage Monogram Avatars, Floating Share Badge & Smart Camera Strip

**What to build:** Upgrade the active **Call** media stage in `crates/xbabel-app/src/ui_call_cockpit.rs`:
- **Camera-off remote tiles:** Render a centered circular monogram avatar (initials derived from participant display name, optional Champagne speaking ring) and a compact dark glass pill at bottom-left with display name and status indicators.
- **Edge-to-edge shared screen:** Remove the dedicated text header bar above the shared screen and replace it with a floating top-left live-share pill (live Champagne dot, localized share caption, and quick `×` stop-sharing button).
- **Smart collapsible camera strip during screen share:** When at least one remote tile has live video, render the 16:9 mini camera strip; when all remote cameras are off, automatically shrink to a compact ~36px participant-chip row; add a collapse/expand chevron icon so the user can give the shared screen full stage area.

**Blocked by:** 01, 03

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_call_cockpit.rs`, `crates/xbabel-app/src/controller/call_cockpit.rs`

- [ ] A unit/Hub-seam test verifies monogram initial extraction and smart camera-strip mode selection (`VideoTiles`, `CompactChips`, `Collapsed`) for remote video on/off and collapsed states.
- [ ] `crates/xbabel-app/src/ui_call_cockpit.rs` renders monogram avatars on camera-off tiles, the floating top-left share pill with stop action, and the smart collapsible camera strip.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
