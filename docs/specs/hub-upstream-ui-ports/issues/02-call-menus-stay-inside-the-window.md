# 02: Call menus stay inside the window

**What to build:** The camera, audio, and share menus of the **Call** scroll when they hold more entries than fit.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/ui_call_cockpit/media.rs`, `crates/xbabel-app/src/ui_call_cockpit/dock_menus.rs` (new), `crates/xbabel-app/src/ui_call_cockpit/mod.rs`, `crates/xbabel-app/src/surface/calls.rs`

**Status:** done

**Upstream:** `508def5b`, `401890bd`

- [x] First step, no change in behaviour: the three menus move from `media.rs` into the new sibling.
- [x] `surface` geometry: the greatest menu height follows from the stage height and never exceeds the space above the dock, also in the compact stage.
- [x] **Hub** UI: a camera menu with 30 cameras stays inside the window and scrolls to the last one (view test).
- [x] **Hub** UI: the audio menu does the same for microphones and speakers. Its noise options stay reachable.
- [x] **Hub** UI: the share menu does the same for 30 X11 windows. The two-row menu on Wayland is unchanged.
- [x] **Hub** UI: a menu with few entries keeps its height of today.
- [x] Headless test at the seam each checkbox names.

## Comments

- The menu stays inside the stage. A compact stage is too short for that, so there the menu may rise above it, up to 320 px and never into the title bar. The audio menu needs more than that space in the smallest window with a compact stage and scrolls there even with few devices.
