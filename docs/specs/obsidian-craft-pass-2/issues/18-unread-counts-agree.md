# 18: Rail badge and list header count the same unread

**What to build:** The rail badge and the list-header count disagree for the same section and **Context** (sweep: Chats 3 vs 2, Groups 9 vs 3, **Channels** 5 vs 2). The rail sums unread *messages* (`unread_sum` in `controller/stream.rs`, called from `area_rail()` in `controller/mod.rs`); the header (`chat_list_header()`) counts unread *rows*. Both now count the same thing: the number of unread **Conversation** / **Channel** rows of that section in the active **Context**. This is not the out-of-scope «Chats count dropped from 12 to 9» list bug.

**Blocked by:** None

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/mod.rs` (`area_rail`), `crates/xbabel-app/src/controller/stream.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs`

- [ ] **Hub** (Chats/Groups): for the same state, the Chats and Groups rail badges equal `chat_list_header()`'s count for that section.
- [ ] **Hub** (Channels): the **Channels** rail badge equals the **Channels** header count.
- [ ] Badges that are not conversation lists (Drafts, Calls) keep their current meaning.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Orchestrator: the rule «count unread rows, not unread messages» was chosen when the ticket was cut, because the header already counts rows and a row count matches what the user sees in the list. If the user prefers message counts, flip the header instead and update this ticket before it is claimed.
