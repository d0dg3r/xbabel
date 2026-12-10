# 05: The `call-cockpit` screen state

**What to build:** In a build with `screenshot-fixtures`, the fixture also attaches a **Call** **Provider** for the same Teams Org **Account** through `HubController::attach_call_provider`. The screen state `call-cockpit` places a 1:1 **Call** with Anna Example through the **Hub**'s own place-call path; the fixture answers at once, so the **Call** is connected. The camera is off, so Anna's monogram **Avatar** shows, and the «Calendar» companion widget is docked. Docking the widget for the screen state changes only the shown layout: the stored widget layout stays as it was. Without the feature, `call-cockpit` is an unknown name. See [spec](../spec.md).

**Blocked by:** 04

**Touches:** `crates/xbabel-app/src/controller/screen_state.rs`, `crates/xbabel-app/src/controller/screenshot_fixture/`, `crates/xbabel-app/src/controller/call_cockpit.rs`, `crates/xbabel-app/src/main.rs`

**Status:** done

- [x] With the feature, after `call-cockpit` is applied, `HubController` reports a connected 1:1 **Call** with Anna on the Teams Org **Account**, placed through the **Hub**'s place-call path against the fixture **Call** **Provider**.
- [x] The **Call** surface shows the camera off and the «Calendar» companion widget docked. Tested on `HubController`.
- [x] Applying `call-cockpit` writes nothing to the store: the stored companion widget layout is the same before and after. Tested on `HubController`.
- [x] Docking a companion widget by a user click still saves the layout as today. Tested on `HubController`.
- [x] Without the feature, `call-cockpit` is an unknown screen state: logged once, ignored. Tested on `HubController` in the default build.
- [x] No **Ringtone** or **CallTone** is requested for the fixture **Call**. Tested on `HubController` with the stand-in computer.

## Comments

- Done on `ticket-readme-screenshots-05`. Seams: `controller/screenshot_fixture/tests.rs` (feature build: connected **Call**, camera off, «Calendar» docked, writes nothing, a widget click saves the shown layout, no **Ringtone** or **CallTone**), `controller/screen_state.rs` tests (default build: `call-cockpit` unknown). The plain «click saves the layout» case stays covered by `cockpit_layout_persists_across_hub_restart`.
- The fixture **Call** **Provider** lives in `controller/screenshot_fixture/call.rs` and reports Anna as a `call_media` tile, so the **Call** stays on the **Hub** surface (no Teams client window). Video start stays unsupported for now; call-frame-budget 01 extends it.
- Beyond `Touches`: `controller/mod.rs` holds two new fields. `screen_state_docked` is the widget a screen state docked for the shown layout only; the next widget click adopts what the user sees and saves it. `screen_state_applying` keeps `set_section` from saving a launch section while a screen state applies, because a connected **Call** opens Calls through `set_section`. `main.rs` needed no change: `attach_dev_fixtures` now attaches both fixture **Provider**s.
- The cockpit tests moved from `call_cockpit.rs` to `controller/call_cockpit/tests.rs` (code matrix), so `call_cockpit.rs` (711 lines) left the ceiling list; the wall-clock allowlist follows the moved lines.
