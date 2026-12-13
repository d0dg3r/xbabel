# 04: A Jitsi join times out

**What to build:** Opening the XMPP WebSocket and the XMPP login each give up after 15 s; the join is then refused as unavailable, like any other transport failure (audit A16). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-jitsi/src/meeting.rs`, `crates/xbabel-jitsi/tests/`

**Status:** ready-for-agent

- [ ] `xbabel-jitsi` meeting run: a transport whose `open` never finishes ends the run with the unavailable refusal after the time limit.
- [ ] `xbabel-jitsi` meeting run: a transport that opens but never answers the login ends the run with the unavailable refusal after the time limit.
