# 06: Browse lists stay the second step

**What to build:** Chats, Groups, and Channels stay three browse lists. Opening a row on a browse list keeps that list beside the stream. Esc returns to that list first. Calls browse stays for history, dial, and SpeedDial.

**Blocked by:** 04 Open a Today reply into the focused stream, 05 Drop the rail; overflow keeps the nine jobs

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/ui_calendar/chat_list_column.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/center.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] **Hub**: Chats, Groups, and Channels stay three browse lists. A Direct, a Group, and a **Channel** remain different work.
- [ ] **Hub**: a browse list keeps its own remembered **Conversation** or **Channel**, filter, and triage.
- [ ] **Hub**: opening a row on a browse list keeps that list beside the stream. The **Today** companion is absent, because the stream was opened from browse.
- [ ] **Hub**: Esc from a stream opened on a browse list returns to that list first, and does not land on **Today**.
- [ ] **Hub**: Calls browse stays for history, dial, and SpeedDial.
- [ ] Shell tests name the browse list view, the stream view, and `main.rs` for Esc.
- [ ] Headless test at the seam each checkbox names.
