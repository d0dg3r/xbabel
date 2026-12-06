# 09: One prepared stream and one send

**What to build:** Chats, Groups, and Channels stay three rail icons. Each remembers its own open **Conversation** or **Channel** and its own filter. A **Context** change hides rows and keeps that memory. The open stream shows one title, the messages, and each **CodeBlock** already in place. The composer sends once, whether the open row is a **Conversation** or a **Channel**. Reactions, a GIF, a scheduled message, typing, a read receipt, and images on the open stream keep working.

**Blocked by:** 01 — One Call end. 06 — Three people searches. 08 — The Hub stops counting pages.

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** ready-for-agent

- [ ] The stream module owns the three remembered opens and the three filters. The **Hub** passes the active rail icon and the active **Context**. Chats, Groups, and Channels stay three icons.
- [ ] `ui_calendar.rs` paints one prepared stream: title, messages, and **CodeBlock**s already placed. It does not join those pieces itself. Images, reactions, a GIF, a scheduled message, typing, and a read receipt still show.
- [ ] `main.rs` sends once through the stream. It does not try a **Conversation** and then a **Channel**.
- [ ] Headless test on the stream module for memory, the prepared stream, and the one send. The shell checkboxes stay open until `ui_calendar.rs` and `main.rs` call the stream. No window.
