# 19: Loaded older messages survive a reload

**What to build:** After «Load older messages», the older messages stay in the stream when the **Hub** loads the latest page again, for example after a reaction, an edit, a deletion or a reply.

**Blocked by:** 18 A Conversation opens at the newest message (keeps the reader's place)

**Touches:** `crates/xbabel-app/src/controller/chats/open_history.rs`, `crates/xbabel-app/src/controller/chats/conversation_actions.rs`

**Status:** done

**Upstream:** none; found in the review of ticket 18

`prepend_older_lines` writes only to the open lines. Every later load replaces them with the latest page plus the live lines, so the older ones vanish under the reader. This was read in the code; no test shows it yet.

- [x] **Hub**: a reload of the open **Conversation** or **Channel** keeps the older messages that were loaded.
- [x] **Hub**: a message that the reload no longer has inside its own page is gone; one older than that page stays.
- [x] **Hub**: a message deleted for good is gone from the older ones too.
- [x] **Hub** UI: the message the user reads stays in place through the reload.
- [x] Headless test at the seam each checkbox names.

## Comments

- 2026-12-31: `OpenHistory::older` holds what was loaded, plus what left the latest page at its top. An edit or a deletion of an older message changes the held copy, because no later page brings it; a reaction comes with the live event. If more than a whole page arrived meanwhile, the stream starts over at the latest page, so there is no unseen hole.
- **Provider** seam: the next older page of Teams Org goes on before the oldest loaded message, also after a reload (`org_history_cursor.rs`).
