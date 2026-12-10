# 04: At most one repaint per frame

**What to build:** While a tile is visible, picture arrivals mark a pending repaint instead of calling `notify` each time; the **Hub** repaints at most once per frame, however many pictures arrive across all streams. Other live Teams events (state, **Participant**s, mute, **Conversation** messages) keep their immediate repaint. Close as `wontfix` with the reason if ticket 02 does not confirm this cost. See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`

**Status:** ready-for-agent

- [ ] `HubController` test: 40 pictures across four streams within one frame request one repaint.
- [ ] `HubController` test: a **Call** state change still requests a repaint at once, also between pictures.
- [ ] The live event loop in `main.rs` uses the controller's pending repaint flag; `frame-budget.sh --call` shows at most one draw per vsync in Calls.
