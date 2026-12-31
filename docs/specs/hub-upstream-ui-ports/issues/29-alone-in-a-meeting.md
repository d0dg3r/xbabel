# 29: Alone in a meeting

**What to build:** Somebody who is the only one left in a meeting is asked whether to stay. Without an answer the **Hub** hangs up, so that no microphone stays open unseen. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller`, `crates/xbabel-app/src/ui_call_cockpit`

**Status:** done

**Upstream:** `588c5e5d`

- [x] **Hub**: after ten minutes alone, the question appears. Without an answer in three minutes, the **Hub** leaves the **Call** in the usual way.
- [x] **Hub**: waiting for the first person never counts. Somebody who joins closes the question, and the time starts over.
- [x] **Hub**: not on **Hold**, not in the **Lobby**, not in a 1:1.
- [x] The time comes in through the tick; the controller reads no clock.

## Comments

- 2026-12-31: the bridge says only for meetings whether somebody else is there. Recorders and people in the **Lobby** are no company. A Jitsi meeting counts as well.
- After it hung up, the **Hub** says once why.
- While Teams reconnects, the time goes on; whoever comes back closes the question.
