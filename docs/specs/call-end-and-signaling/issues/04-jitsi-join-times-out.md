# 04: A Jitsi join times out

**What to build:** Opening the XMPP WebSocket and the XMPP login each give up after 15 s; the join is then refused as unavailable, like any other transport failure (audit A16). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-jitsi/src/meeting.rs`, `crates/xbabel-jitsi/tests/`

**Status:** done

- [x] `xbabel-jitsi` meeting run: a transport whose `open` never finishes ends the run with the unavailable refusal after the time limit.
- [x] `xbabel-jitsi` meeting run: a transport that opens but never answers the login ends the run with the unavailable refusal after the time limit.

## Comments

Done. `JitsiJoinOptions::connect_timeout` (15 s in the **Hub** and the live test) bounds open plus login with one `tokio::time::timeout`; a timeout is `MeetingRefusal::Unavailable`. Tests in `crates/xbabel-jitsi/tests/provider/timeouts.rs` with a 300 ms limit (RED: the old run never refused).
