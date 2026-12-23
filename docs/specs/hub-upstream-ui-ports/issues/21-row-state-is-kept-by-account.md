# 21: Row state is kept by Account

**What to build:** When two **Account**s list the same **Conversation** id, an edit, a reply, a receipt or a typing hint of one row never reaches the row of the other.

**Blocked by:** 20 The open row carries its Account

**Touches:** `crates/xbabel-app/src/controller/chats/message_actions.rs`, `crates/xbabel-app/src/controller/chats/open_read_receipts.rs`, `crates/xbabel-app/src/controller/chats/conversation_actions.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-app/src/controller/chats/call_from_chat.rs`, `crates/xbabel-app/src/controller/people.rs`, `crates/xbabel-app/src/controller/today.rs`

**Status:** ready-for-agent

**Upstream:** none; found in the review of ticket 20

These places keep or look up state by **Conversation** id only. They are older than ticket 20 and were read in the code; no test shows them yet.

- [ ] **Hub**: a started edit, reply, delete question or undo ends when the row of the other **Account** opens; nothing goes to one **Account** with a message id of the other.
- [ ] **Hub**: read receipts load for, and show in, the row of their own **Account** only.
- [ ] **Hub**: a typing hint shows only in the row of the **Account** it arrived on.
- [ ] **Hub**: opening a **Conversation** from a person, a shared list or Today uses the **Account** that is known there.
- [ ] **Hub**: the person sheet and the **Presence** of the open row come from its own **Account**.
- [ ] Headless test at the seam each checkbox names.
