# 06: Cards and code are prepared once per message

**What to build:** A **Conversation** with many cards scrolls smoothly. Card text and the colours of a **CodeBlock** are prepared once, not on every frame.

**Blocked by:** 05 Stream pictures use bounded memory (same stream file)

**Touches:** `crates/xbabel-app/src/controller/stream.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/controller/chats/mod.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/mod.rs`

**Status:** done

**Upstream:** `14f2b0f0` (work per frame)

- [x] First step: measure an open **Conversation** with many cards with the frame probe, before and after. Both readings go under Comments.
- [x] **Hub**: the prepared stream carries the lines of each card. Preparing the unchanged stream again reads no card JSON again.
- [x] **Hub**: an edited card, a new message, and a change of **InterfaceLanguage** show the new content.
- [x] **Hub**: the same card content shows the same lines as before this ticket, including the stand-in for a card without text.
- [x] **Hub**: the prepared stream carries the coloured lines of each **CodeBlock** the same way.
- [x] **Hub** UI: the stream paints prepared lines; it reads no card JSON and colours no code while painting.
- [x] Headless test at the seam each checkbox names.

## Comments

Frame probe, `chat-cards` (60 messages, each with a card and a **CodeBlock** of 16 lines), dev build in the headless screenshot jail, section Chats, similar load:

| State | draw p50 | draw p95 |
| --- | --- | --- |
| before | 105 ms | 115 ms |
| cards and colours prepared once | 102 ms | 110 ms |
| and a **CodeBlock** drawn as one text | 33 ms | 38 ms |

- Reading the cards and colouring the code was a small part of a frame. The cost was one element for each word of code, so a **CodeBlock** is now one text with coloured ranges (`ui_calendar/code_text.rs`).
- A long line of code now wraps like text, no longer word by word as separate boxes.
- `XBABEL_SCREEN=chat-cards` (dev fixtures) opens this **Conversation** again for a later reading.
