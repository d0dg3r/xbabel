# 02: Unified Conversation list (DMs + private rooms)

**What to build:** Enabled Matrix **Account**s contribute **Conversation** summaries (DMs + non-public joined rooms) into the same cached Chats inbox as Teams, with account badge and **Context** filter.

**Blocked by:** 01 — Matrix Account + Fake ChatProvider

**Status:** done

- [x] Fake Matrix provider list merges into `visible_conversations` beside Teams under **Context** All/Work/Personal.
- [x] Publicish lobbies are excluded; DMs and private groups remain (`filter_inbox_conversations` / `ConversationKind::is_stored`).
- [x] Cached summaries survive provider errors without wiping Teams rows (existing `refresh_live_inbox` seam; Matrix attaches as another `ChatProvider`).
