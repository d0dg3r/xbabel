# 20: The open row carries its Account

**What to build:** When two **Account**s list the same **Conversation** or **Channel** id, everything the user sees and does stays on the **Account** the row was opened on.

**Blocked by:** 13 A Teams message link opens in the Hub (rows remember their **Account**)

**Touches:** `crates/xbabel-app/src/controller/chats/mod.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/controller/chats/open_history.rs`, `crates/xbabel-app/src/controller/chats/pending_messages.rs`, `crates/xbabel-app/src/controller/drafts.rs`, `crates/xbabel-app/src/ui_drafts.rs`, `crates/xbabel-app/src/controller/settings.rs`

**Status:** done

**Upstream:** none; found in the review of ticket 13

The **Account** of the open row is kept beside it, in `selected_conversation_account`, and live lines are kept by id only. The cases below are older than ticket 13. Live lines and sends are now kept by **Account** and id; the tests are in `controller/tests/open_row_account.rs`.

- [x] **Hub**: a message that failed on one **Account** does not show, and offers no retry, in the row of the other.
- [x] **Hub**: accepting a **DraftProposal** opens the **Conversation** on the **Account** the draft was made for.
- [x] **Hub**: opening a row that fails leaves the open row on its own **Account**.
- [x] **Hub**: removing an **Account** closes its open row, also when another **Account** lists the same id.
- [x] Headless test at the seam each checkbox names.

Found on the way and fixed with it: a message that arrives on one **Account** showed in the row of the other; a send of one **Account** held back the sends of the other; a **DraftProposal** showed above the composer of the other row; removing an **Account** closed an open **Channel** of another one.
