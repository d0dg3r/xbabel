# 21: Row state is kept by Account

**What to build:** When two **Account**s list the same **Conversation** id, an edit, a reply, a receipt or a typing hint of one row never reaches the row of the other.

**Blocked by:** 20 The open row carries its Account

**Touches:** `crates/xbabel-app/src/controller/chats/message_actions.rs`, `crates/xbabel-app/src/controller/chats/open_read_receipts.rs`, `crates/xbabel-app/src/controller/chats/conversation_actions.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-app/src/controller/chats/call_from_chat.rs`, `crates/xbabel-app/src/controller/people.rs`, `crates/xbabel-app/src/controller/today.rs`

**Status:** done

**Upstream:** none; found in the review of ticket 20

These places keep or look up state by **Conversation** id only. They are older than ticket 20 and were read in the code; no test shows them yet.

- [x] **Hub**: a started edit, reply, delete question or undo ends when the row of the other **Account** opens; nothing goes to one **Account** with a message id of the other.
- [x] **Hub**: read receipts load for, and show in, the row of their own **Account** only.
- [x] **Hub**: a typing hint shows only in the row of the **Account** it arrived on.
- [x] **Hub**: opening a **Conversation** from a person, a shared list or Today uses the **Account** that is known there.
- [x] **Hub**: the person sheet and the **Presence** of the open row come from its own **Account**.
- [x] Headless test at the seam each checkbox names.

## Comments

- 2026-12-30 (agent): Work of 2026-12-23 carried over from the other machine; tests in `controller/tests/row_state_account.rs`. The three checked boxes have their own **Hub** tests. Still open:
  - Box 4: the person card and Today are tested. The people list in Calls (`run_calls_person_path`) is changed but has no test.
  - Box 5: e-mail in the title and on the person card is tested. The **Presence** of the open row is not.
  - `controller/people.rs:1197` still looks up a Direct **Conversation** by id only.
- 2026-12-30 (agent): The open points are closed. New **Hub** tests for the people list in Calls, the **Presence** of the open row, the person card of a running **Call**, and the title in the call pill. The last two were red: both looked up the **Conversation** by id only and showed the other **Account**. Not checked with two live Teams **Account**s.
