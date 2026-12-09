# 18: Rail badge and list header count the same unread

**What to build:** The rail badge and the list-header count disagree for the same section and **Context** (sweep: Chats 3 vs 2, Groups 9 vs 3, **Channels** 5 vs 2). The rail sums unread *messages* (`unread_sum` in `controller/stream.rs`, called from `area_rail()` in `controller/mod.rs`); the header (`chat_list_header()`) counts unread *rows*. Both now count the same thing: the number of unread **Conversation** / **Channel** rows of that section in the active **Context**. This is not the out-of-scope «Chats count dropped from 12 to 9» list bug.

**Blocked by:** None

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/mod.rs` (`area_rail`), `crates/xbabel-app/src/controller/stream.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs`

- [x] **Hub** (Chats/Groups): for the same state, the Chats and Groups rail badges equal `chat_list_header()`'s count for that section. — `chats_rail_badge_equals_the_chats_header_count`, `groups_rail_badge_equals_the_groups_header_count`
- [x] **Hub** (Channels): the **Channels** rail badge equals the **Channels** header count. — `channels_rail_badge_equals_the_channels_header_count`
- [x] Badges that are not conversation lists (Drafts, Calls) keep their current meaning. — `drafts_rail_badge_counts_pending_drafts_of_the_active_context`, `calls_rail_entry_carries_no_badge_beside_unread_rows`
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Orchestrator: the rule «count unread rows, not unread messages» was chosen when the ticket was cut, because the header already counts rows and a row count matches what the user sees in the list. If the user prefers message counts, flip the header instead and update this ticket before it is claimed.
- Implementer: rail and header now read one Hub method, `unread_rows_in(section)` in `controller/chats/chat_list.rs`. `unread_sum` lost its only caller and is gone; its three internal tests went with it, and the rail tests in `controller/tests/chats.rs` that asserted message sums now assert row counts. Today's «N ungelesen» (`total_unread` over messages) and the tray (`tray_unread_rows`) never used `unread_sum` and are unchanged.
