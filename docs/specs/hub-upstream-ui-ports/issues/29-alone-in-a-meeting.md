# 29: Alone in a meeting

**What to build:** Somebody who is the only one left in a meeting is asked whether to stay. Without an answer the **Hub** hangs up, so that no microphone stays open unseen. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller`, `crates/xbabel-app/src/ui_call_cockpit`

**Status:** ready-for-agent

**Upstream:** `588c5e5d`

- [ ] **Hub**: after ten minutes alone, the question appears. Without an answer in three minutes, the **Hub** leaves the **Call** in the usual way.
- [ ] **Hub**: waiting for the first person never counts. Somebody who joins closes the question, and the time starts over.
- [ ] **Hub**: not on **Hold**, not in the **Lobby**, not in a 1:1.
- [ ] The time comes in through the tick; the controller reads no clock.
