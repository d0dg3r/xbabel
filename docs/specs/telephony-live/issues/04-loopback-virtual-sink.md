# 04: Loopback samples at a virtual sink

**What to build:** Two local SIP endpoints in one process place a **Call** and deliver audio samples to a virtual sink. The fake registrar and the fake **CallProvider** that **Hub** tests already use stay in place. The run needs no sound card, no D-Bus session, and no registrar.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-sip/src/lib.rs`

**Status:** ready-for-agent

- [ ] The SIP adapter delivers samples from a local loopback **Call** to a virtual sink. G.711 and audio-only stay as they are.
- [ ] The fake registrar and the fake **CallProvider** still serve **Hub** tests. This slice does not add a **Hub** seam.
- [ ] The loopback test opens no sound card, no session bus, and no registrar.
- [ ] Headless test on the SIP adapter for each checkbox above.
