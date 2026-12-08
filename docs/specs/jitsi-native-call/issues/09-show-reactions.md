# 09: Show reactions

**What to build:** Reactions that others send in a Jitsi meeting (raised hand, applause, and the rest of the jitsi-meet set) appear briefly in the cockpit next to the sender. The **Hub** does not send reactions.

**Blocked by:** 07

**Touches:** `crates/xbabel-jitsi/`, `crates/xbabel-app/src/controller/call_cockpit.rs`, `crates/xbabel-app/src/ui_call_cockpit/media.rs`

**Status:** ready-for-agent

- [ ] **Provider** `xbabel-jitsi`: a bridge `EndpointMessage` with `name: "reactions"` yields a reaction event with sender and reaction ids; unknown payloads are ignored.
- [ ] **Hub**: the cockpit state shows the reaction next to that **Participant** for a short time, then clears it. There is no send path.
- [ ] `ui_call_cockpit/media.rs` renders the reaction the **Hub** returned.
