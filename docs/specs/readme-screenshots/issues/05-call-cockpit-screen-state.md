# 05: The `call-cockpit` screen state

**What to build:** In a build with `screenshot-fixtures`, the fixture also attaches a **Call** **Provider** for the same Teams Org **Account** through `HubController::attach_call_provider`. The screen state `call-cockpit` places a 1:1 **Call** with Anna Example through the **Hub**'s own place-call path; the fixture answers at once, so the **Call** is connected. The camera is off, so Anna's monogram **Avatar** shows, and the «Calendar» companion widget is docked. Docking the widget for the screen state changes only the shown layout: the stored widget layout stays as it was. Without the feature, `call-cockpit` is an unknown name. See [spec](../spec.md).

**Blocked by:** 04

**Touches:** `crates/xbabel-app/src/controller/screen_state.rs`, `crates/xbabel-app/src/controller/screenshot_fixture/`, `crates/xbabel-app/src/controller/call_cockpit.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] With the feature, after `call-cockpit` is applied, `HubController` reports a connected 1:1 **Call** with Anna on the Teams Org **Account**, placed through the **Hub**'s place-call path against the fixture **Call** **Provider**.
- [ ] The **Call** surface shows the camera off and the «Calendar» companion widget docked. Tested on `HubController`.
- [ ] Applying `call-cockpit` writes nothing to the store: the stored companion widget layout is the same before and after. Tested on `HubController`.
- [ ] Docking a companion widget by a user click still saves the layout as today. Tested on `HubController`.
- [ ] Without the feature, `call-cockpit` is an unknown screen state: logged once, ignored. Tested on `HubController` in the default build.
- [ ] No **Ringtone** or **CallTone** is requested for the fixture **Call**. Tested on `HubController` with the stand-in computer.
