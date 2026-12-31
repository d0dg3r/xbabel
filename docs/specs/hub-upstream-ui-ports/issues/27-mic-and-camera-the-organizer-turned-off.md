# 27: Mic and camera the organizer turned off

**What to build:** A user whose microphone or camera was turned off by the organizer sees that, instead of pressing a button that does nothing. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call`, `crates/xbabel-app/src/controller`, `crates/xbabel-app/src/ui_call_cockpit`

**Status:** done

**Upstream:** `05963cb0`

- [x] **Provider** seam: the limits of this **Account** in the roster (the engine reads them already, `roster.rs`) reach the **Hub** as a **Call** event.
- [x] **Hub**: while the microphone is turned off for me, I am muted, and unmuting is not offered. The same for the camera.
- [x] **Hub**: one line says that it was turned off, and one that it is allowed again. Nothing turns on by itself.
- [x] **Call Cockpit**: both dock buttons look unavailable and say why.

## Comments

- 2026-12-31: `organizer_limits.rs` in the bridge joins what the meeting says for all attendees with what the roster says for this **Account**, per **Call**. A **Call** taken back from **Hold** says it again. Organizers and presenters are never limited.
- While the microphone is turned off, «you are speaking while muted» stays silent: unmuting would not help.
