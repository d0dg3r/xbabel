# 20: The open row carries its Account

**What to build:** When two **Account**s list the same **Conversation** or **Channel** id, everything the user sees and does stays on the **Account** the row was opened on.

**Blocked by:** 13 A Teams message link opens in the Hub (rows remember their **Account**)

**Touches:** `crates/xbabel-app/src/controller/chats/mod.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/controller/chats/open_history.rs`, `crates/xbabel-app/src/controller/chats/pending_messages.rs`, `crates/xbabel-app/src/controller/drafts.rs`, `crates/xbabel-app/src/ui_drafts.rs`, `crates/xbabel-app/src/controller/settings.rs`

**Status:** ready-for-agent

**Upstream:** none; found in the review of ticket 13

The **Account** of the open row is kept beside it, in `selected_conversation_account`, and live lines are kept by id only. The cases below are older than ticket 13. They were read in the code; no test shows them yet.

- [ ] **Hub**: a message that failed on one **Account** does not show, and offers no retry, in the row of the other.
- [ ] **Hub**: accepting a **DraftProposal** opens the **Conversation** on the **Account** the draft was made for.
- [ ] **Hub**: opening a row that fails leaves the open row on its own **Account**.
- [ ] **Hub**: removing an **Account** closes its open row, also when another **Account** lists the same id.
- [ ] Headless test at the seam each checkbox names.
