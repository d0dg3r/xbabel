# 18: A Conversation opens at the newest message

**What to build:** Opening a **Conversation** or **Channel** shows its newest message. New messages stay in view while the user reads at the end, and do not move the stream while the user reads further up.

**Blocked by:** 06 Cards and code are prepared once per message (same stream file)

**Touches:** `crates/xbabel-app/src/ui_calendar/stream_scroll.rs` (new), `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/mod.rs`, `crates/xbabel-app/src/main.rs`

**Status:** done

**Upstream:** none; found while judging the wave

The stream scrolls, but nothing in the **Hub** holds or sets its position. The **In-Call-Chat** already follows its newest line; that rule is the model.

- [x] First step: a view test with more messages than fit shows where the stream stands after opening today. The reading goes under Comments.
- [x] **Hub** UI: opening a **Conversation** or **Channel** longer than the window shows its newest message, also when the history arrives after the opening (view test).
- [x] **Hub** UI: changing to another **Conversation** shows the newest message there and takes no position over.
- [x] **Hub** UI: a message that arrives while the newest one is in view scrolls into view.
- [x] **Hub** UI: a message that arrives while the user reads further up moves nothing.
- [x] **Hub** UI: an own sent message scrolls into view from any position.
- [x] **Hub** UI: loading older messages keeps the message the user was reading in place.
- [x] **Hub** UI: a picture that finishes loading does not push the newest message out of view when it was in view.
- [x] **Hub** UI: the **In-Call-Chat** behaves as today.
- [x] Headless test at the seam each checkbox names.

## Comments

- `main.rs` is frozen and may only shrink. The scroll state is a type of its own, like the one of the **Call** cockpit.
- Reading before the change: with 60 messages in a window of 1200 × 700 the stream stood at the oldest message after opening. So it did after a history that arrived later, and after a message that arrived or was sent.
- The place is set between layout and paint of one frame (`stream_scroll.rs`), so nothing jumps a frame later.
- «Load older messages» can give the first message a smaller row, because it joins the group above. Then the message below it is the one that stays in place.
- Unfolding a message at the end keeps its start in place instead of following the end.
- Every opening shows the newest message, also of the row that is already open and of the same id on another **Account** (found in review). Coming back from Today or the calendar without opening anything keeps the place.
- An unfolded message stays unfolded when older messages load; the state was kept by position before (found in review).
- Found in review, older than this ticket: a reload drops the older messages the user loaded. That is ticket 19.
- Found on the way and fixed: a long message made of many short lines showed «Show more» but was not folded, because the toolkit counts wrapped lines only.
