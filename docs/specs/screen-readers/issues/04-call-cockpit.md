# 04: The Call Cockpit has names

**What to build:** A person who cannot see the **Call Cockpit** can answer, mute, share and hang up, and knows what is on. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/ui_call_cockpit/`, `crates/xbabel-app/src/ui_calendar/calls.rs`

**Status:** ready-for-agent

- [ ] `ui_*.rs` seam: microphone, camera, share, hold and hang up have a name and an on or off state.
- [ ] `ui_*.rs` seam: the menus of the dock and their entries have names; the volume has a value.
- [ ] `ui_*.rs` seam: an incoming **Call** has the caller's name, and its answer and decline buttons can be pressed.
- [ ] `ui_*.rs` seam: each tile says who it is, muted, hand raised and external.
- [ ] `ui_*.rs` seam: the bars (lobby, second **Call**, alone, timer, room sound) are read.
