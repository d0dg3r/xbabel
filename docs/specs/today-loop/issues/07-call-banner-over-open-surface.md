# 07: Call banner over the open surface

**What to build:** An incoming **Call** appears as a banner over the open surface. Hangup or reject returns to that same surface. Hangup opens **Today** only when nothing else was open.

**Blocked by:** 04 Open a Today reply into the focused stream

**Touches:** `crates/xbabel-app/src/controller/call.rs`, `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/ui_calendar/center.rs`, `crates/xbabel-app/src/ui_calendar/calls.rs`, `crates/xbabel-app/src/hub_tick.rs`

**Status:** ready-for-agent

- [ ] **Hub**: an incoming **Call** appears as a banner over the open surface, including a focused stream opened from **Today**. The ring does not replace that stream.
- [ ] **Hub**: hangup or reject returns to that same surface.
- [ ] **Hub**: hangup opens **Today** only when nothing else was open. A stream that was open stays the return surface.
- [ ] Shell tests name the call banner chrome and the surface it sits over.
- [ ] Headless test at the seam each checkbox names.
