# 18: A Conversation opens at the newest message

**What to build:** Opening a **Conversation** or **Channel** shows its newest message. New messages stay in view while the user reads at the end, and do not move the stream while the user reads further up.

**Blocked by:** 06 Cards and code are prepared once per message (same stream file)

**Touches:** `crates/xbabel-app/src/ui_calendar/stream_scroll.rs` (new), `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/mod.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

**Upstream:** none; found while judging the wave

The stream scrolls, but nothing in the **Hub** holds or sets its position. The **In-Call-Chat** already follows its newest line; that rule is the model.

- [ ] First step: a view test with more messages than fit shows where the stream stands after opening today. The reading goes under Comments.
- [ ] **Hub** UI: opening a **Conversation** or **Channel** longer than the window shows its newest message, also when the history arrives after the opening (view test).
- [ ] **Hub** UI: changing to another **Conversation** shows the newest message there and takes no position over.
- [ ] **Hub** UI: a message that arrives while the newest one is in view scrolls into view.
- [ ] **Hub** UI: a message that arrives while the user reads further up moves nothing.
- [ ] **Hub** UI: an own sent message scrolls into view from any position.
- [ ] **Hub** UI: loading older messages keeps the message the user was reading in place.
- [ ] **Hub** UI: a picture that finishes loading does not push the newest message out of view when it was in view.
- [ ] **Hub** UI: the **In-Call-Chat** behaves as today.
- [ ] Headless test at the seam each checkbox names.

## Comments

- `main.rs` is frozen at 1978 lines and may only shrink. The scroll state is a type of its own, like the one of the **Call** cockpit.
