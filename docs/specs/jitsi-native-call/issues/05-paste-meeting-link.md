# 05: Paste a meeting link in Calls

**What to build:** Calls gets a field where a meeting link is pasted and joined. A Teams Org link routes as Smart-Join does. Every other `http(s)` link tries Jitsi natively, which also finds self-hosted servers on any host name. A link that is not Jitsi, or any fallback outcome, opens the **MeetingStage**. The dial field for SIP and phone targets stays as it is.

**Blocked by:** 03

**Touches:** `crates/xbabel-app/src/controller/stage.rs`, `crates/xbabel-app/src/controller/dial.rs`, `crates/xbabel-app/src/ui_call_cockpit/dial.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] **Hub**: joining a pasted `https://` link on a host that is not `meet.jit.si` or `jitsi.*` calls `join_meeting` on the Jitsi provider; when the provider reports «not Jitsi», the **MeetingStage** opens for that URL.
- [ ] **Hub**: a pasted Teams Org meeting link starts the Org **Call** as `join_event_meeting` does; a Meet or Zoom link opens the **MeetingStage** directly without trying Jitsi.
- [ ] **Hub**: text that is not an `http(s)` URL is refused with a catalog message and starts nothing.
- [ ] **Hub**: the SIP/phone dial field keeps its behaviour (existing dial tests stay green).
- [ ] `ui_call_cockpit/dial.rs` renders the link field and join control with bilingual catalog labels; `main.rs` calls the **Hub** join on submit.
