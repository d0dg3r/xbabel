# 11: The Conversation title keeps its space

**What to build:** In a small window the title of the open **Conversation** stays readable. Buttons of the header give way first.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/surface/conversation.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`

**Status:** ready-for-agent

**Upstream:** `8f7d6a7b`

With list and inspector open at the smallest window (1024 px), the buttons leave roughly 50 to 110 px for the title. This is computed from the code, not seen.

- [ ] `surface` geometry: from the header width and the available actions follows which actions show directly and which move into one overflow menu. The title keeps at least 160 px, or all its text if that is shorter.
- [ ] `surface` geometry: back, call, and video stay direct at every width the window allows. The two **Babelfish** actions move first, then the mail action that opens the **Person** card, then the inspector switch.
- [ ] `surface` geometry: at a wide window every action shows directly, as today.
- [ ] **Hub** UI: `chat_thread.rs` follows that rule, and every moved action works from the menu.
- [ ] Headless test at the seam each checkbox names.
