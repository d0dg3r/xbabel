# 04: CallReport after hangup

**What to build:** After a Teams Org **Call** that collected audio samples, **Calls** shows a **CallReport** card with codec, bitrate, loss, and dropouts. No samples: no card. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call/engine_event.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-app/src/controller/call_history.rs`, `crates/xbabel-app/src/ui_calendar/calls.rs`, `crates/xbabel-app/src/controller/interface_language/copy_call_cockpit.rs`

**Status:** ready-for-agent

- [ ] `xbabel-teams`: engine audio samples (codec, bytes, loss, concealed samples) reach the **Hub** during the **Call**.
- [ ] `HubController`: after hangup, a **Call** with samples yields a **CallReport** with codec, bitrate, loss, and dropouts; a **Call** with no samples yields none.
- [ ] `HubController`: the card stays until close or the next **Call**; it is not written to call history or SQLite; **CallHealth** stays the live header indicator during the **Call**.
- [ ] `HubController`: Teams Personal, Jitsi, and SIP **Call**s yield no Teams Org **CallReport**.
- [ ] `ui_calendar/calls.rs`: **Calls** draws the card from the controller.
- [ ] Headless test at the seam each checkbox names.

## Comments
