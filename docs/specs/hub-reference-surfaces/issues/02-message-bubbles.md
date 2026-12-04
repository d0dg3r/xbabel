# 02: Message bubbles

**What to build:** In an open **Conversation**, a group **Conversation**, and a **Channel**, the user's own messages sit on the right and everyone else's sit on the left. Own messages use the quiet gold wash on navy. Other messages use the card surface, one step on the navy family. The message column shows no filled gold button.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/surface.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/controller/chats.rs`

**Status:** ready-for-agent

- [ ] The **Hub** places the user's own message on the right and another person's message on the left, for a direct **Conversation**, a group **Conversation**, and a **Channel**.
- [ ] The **surface** seam paints an own message with the quiet gold wash, and that wash is not the filled gold role. Another person's message uses the card surface.
- [ ] A message column with no commit-or-enter action exposes no filled gold role. A **CodeBlock** is not required for this slice.
- [ ] Headless test on `HubController` for the three placements. Headless test on the **surface** seam for the wash, the card surface, and the absent filled gold role.
