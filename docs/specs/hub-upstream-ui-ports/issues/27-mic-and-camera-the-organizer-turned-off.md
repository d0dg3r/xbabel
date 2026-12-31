# 27: Mic and camera the organizer turned off

**What to build:** A user whose microphone or camera was turned off by the organizer sees that, instead of pressing a button that does nothing. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call`, `crates/xbabel-app/src/controller`, `crates/xbabel-app/src/ui_call_cockpit`

**Status:** ready-for-agent

**Upstream:** `05963cb0`

- [ ] **Provider** seam: the limits of this **Account** in the roster (the engine reads them already, `roster.rs`) reach the **Hub** as a **Call** event.
- [ ] **Hub**: while the microphone is turned off for me, I am muted, and unmuting is not offered. The same for the camera.
- [ ] **Hub**: one line says that it was turned off, and one that it is allowed again. Nothing turns on by itself.
- [ ] **Call Cockpit**: both dock buttons look unavailable and say why.
