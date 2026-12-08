# 01: Jitsi Provider joins as a guest with audio both ways

**What to build:** A new **Provider** crate `xbabel-jitsi` with a `CallProvider` that joins a Jitsi meeting URL as a guest and carries audio both ways. It reads the deployment's `config.js` (domain, anonymous domain, MUC, focus, WebSocket) and logs in with SASL ANONYMOUS over XMPP-WebSocket. It sends the Jicofo conference request and joins the MUC with the endpoint id equal to the first 8 characters of the bound JID, the spec's capability set, `SourceInfo` and the profile display name. It answers Jicofo's `session-initiate` on the workspace `libwebrtc` and opens the SCTP bridge channel. Microphone on, camera off. `set_muted` updates `SourceInfo`, `hangup` sends `session-terminate` and leaves the MUC. A browser `session-initiate` (P2P) is declined. The Hub does not call it yet. Port from `spikes/jitsi-native` (branch `prototype/jitsi-native`), with tests.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-jitsi/` (new), `Cargo.toml`

**Status:** ready-for-agent

- [ ] **Provider** `xbabel-jitsi`: from a meeting URL whose origin serves a Jitsi `config.js`, `join_meeting` performs login → conference request (retrying while `ready=false`) → MUC join → `session-accept`, against a scriptable XMPP peer that replays the spike's stanzas. The `session-accept` carries `audio`, `video` and `data` contents, a local audio source named `<endpoint>-a0`, and the DTLS/ICE transport.
- [ ] **Provider** `xbabel-jitsi`: disco#info answers with the spec's capability set, including `json-encoded-sources` and `ssrc-rewriting-1`, without `rtp-mid-demux` or E2EE. The MUC resource is the first 8 characters of the bound JID username.
- [ ] **Provider** `xbabel-jitsi`: `<json-message>` sources expand into Jingle sources (LJM `expandSourcesFromJson`). Jingle→SDP explodes one recv m-line per remote source, never reusing a mid. `source-add`, `source-remove` and bridge `AudioSourcesMap`/`VideoSourcesMap` each produce the expected remote SDP. These are pure-function tests.
- [ ] **Provider** `xbabel-jitsi`: a URL whose origin serves no Jitsi `config.js` reports «not Jitsi» without opening XMPP.
- [ ] **Provider** `xbabel-jitsi`: `set_muted` publishes the new `SourceInfo` mute state; `hangup` sends `session-terminate` and MUC unavailable, and `call_state` ends. A `session-initiate` from a non-focus occupant is answered with `session-terminate`/`decline`.
- [ ] **Provider** `xbabel-jitsi`: async work runs on a Tokio handle passed in; the `CallProvider` side is synchronous over mpsc command/event channels (shape of `TeamsOrgLiveCallProvider`).
- [ ] An `#[ignore]` live test joins a local docker-jitsi-meet room with a headless browser **Participant** and asserts that audio arrives both ways. It is not in the quality gate.
- [ ] Nothing from the Jitsi session is written to disk.
