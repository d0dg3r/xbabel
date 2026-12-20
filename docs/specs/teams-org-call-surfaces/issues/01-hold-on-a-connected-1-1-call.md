# 01: Hold on a connected 1:1 Call

**What to build:** On a connected Teams Org 1:1 **Call**, the dock offers **Hold**. Local **Hold** shows «Gehalten» and the button becomes «Fortsetzen». Remote **Hold** shows «Die Gegenseite hält» and offers no resume. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call/engine_event.rs`, `crates/xbabel-teams/src/org_call/fake_transport.rs`, `crates/xbabel-app/src/controller/call_hold.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-app/src/ui_call_cockpit/media.rs`, `crates/xbabel-app/src/controller/interface_language/copy_call_cockpit.rs`

**Status:** ready-for-agent

- [ ] `xbabel-teams`: **Hold** on/off maps to the engine hold command; engine hold state (active, local, remote) becomes a **Hub** call event.
- [ ] `HubController`: a connected Teams Org 1:1 **Call** can send **Hold** on and off; a meeting **Call** sends none.
- [ ] `HubController`: local **Hold** reports «Gehalten» / «On hold»; remote **Hold** reports «Die Gegenseite hält» / «The other side is holding» and offers no resume; the user can still place a local **Hold** while the other side holds.
- [ ] `HubController`: hold or resume failure shows once in the cockpit; mute, camera, and share stay as the engine left them; after resume, camera and share stay off until the user turns them on.
- [ ] `HubController`: Teams Personal, Jitsi, and SIP **Call**s offer no Teams Org **Hold**.
- [ ] `ui_call_cockpit/media.rs` (or its sibling if the file would pass 1200 lines): the dock draws «Halten» / «Hold» and «Fortsetzen» / «Resume» from the controller; mute, camera, share, and hangup stay on the dock.
- [ ] Headless test at the seam each checkbox names.

## Comments
