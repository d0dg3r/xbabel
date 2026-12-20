# 02: Lobby wait and refused admit

**What to build:** When this **Account** waits in a Teams Org **Lobby**, the cockpit says so and hangup stays available. A refused «Zulassen» or «Alle zulassen» shows once on the existing **Lobby** bar. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call/engine_event.rs`, `crates/xbabel-app/src/controller/call_lobby.rs`, `crates/xbabel-app/src/ui_call_cockpit/lobby_bar.rs`, `crates/xbabel-app/src/ui_call_cockpit/jitsi_wait.rs`, `crates/xbabel-app/src/controller/interface_language/copy_call_cockpit.rs`

**Status:** ready-for-agent

- [ ] `xbabel-teams`: engine self-**Lobby** waiting maps to a **Hub** call event; admit-failed and admit-all-failed notices reach the **Hub**.
- [ ] `HubController`: self-wait shows the waiting line; hangup ends the wait; admit clears it and the normal **Call** surface returns.
- [ ] `HubController`: a refused «Zulassen» / «Admit» shows once on the **Lobby** bar; a refused «Alle zulassen» / «Admit all» shows once; «Zulassen» and «Alle zulassen» stay; there is no «Ablehnen».
- [ ] `ui_call_cockpit`: the wait surface and the **Lobby** bar draw those controller lines; Jitsi wait stays the Jitsi path.
- [ ] Headless test at the seam each checkbox names.

## Comments
