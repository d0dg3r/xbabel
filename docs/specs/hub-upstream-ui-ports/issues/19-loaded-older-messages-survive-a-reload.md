# 19: Loaded older messages survive a reload

**What to build:** After «Load older messages», the older messages stay in the stream when the **Hub** loads the latest page again, for example after a reaction, an edit, a deletion or a reply.

**Blocked by:** 18 A Conversation opens at the newest message (keeps the reader's place)

**Touches:** `crates/xbabel-app/src/controller/chats/open_history.rs`, `crates/xbabel-app/src/controller/chats/conversation_actions.rs`

**Status:** ready-for-agent

**Upstream:** none; found in the review of ticket 18

`prepend_older_lines` writes only to the open lines. Every later load replaces them with the latest page plus the live lines, so the older ones vanish under the reader. This was read in the code; no test shows it yet.

- [ ] **Hub**: a reload of the open **Conversation** or **Channel** keeps the older messages that were loaded.
- [ ] **Hub**: a message that the reload no longer has inside its own page is gone; one older than that page stays.
- [ ] **Hub**: a message deleted for good is gone from the older ones too.
- [ ] **Hub** UI: the message the user reads stays in place through the reload.
- [ ] Headless test at the seam each checkbox names.
