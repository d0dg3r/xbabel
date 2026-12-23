# 06: Cards and code are prepared once per message

**What to build:** A **Conversation** with many cards scrolls smoothly. Card text and the colours of a **CodeBlock** are prepared once, not on every frame.

**Blocked by:** 05 Stream pictures use bounded memory (same stream file)

**Touches:** `crates/xbabel-app/src/controller/stream.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/controller/chats/mod.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/mod.rs`

**Status:** ready-for-agent

**Upstream:** `14f2b0f0` (work per frame)

- [ ] First step: measure an open **Conversation** with many cards with the frame probe, before and after. Both readings go under Comments.
- [ ] **Hub**: the prepared stream carries the lines of each card. Preparing the unchanged stream again reads no card JSON again.
- [ ] **Hub**: an edited card, a new message, and a change of **InterfaceLanguage** show the new content.
- [ ] **Hub**: the same card content shows the same lines as before this ticket, including the stand-in for a card without text.
- [ ] **Hub**: the prepared stream carries the coloured lines of each **CodeBlock** the same way.
- [ ] **Hub** UI: the stream paints prepared lines; it reads no card JSON and colours no code while painting.
- [ ] Headless test at the seam each checkbox names.
