# 01: Cached Conversation List

**What to build:** The Chats section shows saved **Conversation**s as soon as the Hub opens, with the account badge, title, unread count, and latest line. The **Context** filter matches the calendar. The command palette still searches **UnifiedEvent**s only.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] The local cache stores and reloads **Conversation** summaries for both Teams **Account**s, including title, unread count, latest line, **Account**, and **Context**.
- [x] Chats renders that cache on startup and drops the Feature #2 placeholder. An empty cache shows an empty inbox.
- [x] The active **Context** hides **Conversation**s that belong to another **Context**.
- [x] The cache holds 1:1 chats, group chats, and bot chats only. Channels and meeting chats are not stored.
- [x] The command palette still searches **UnifiedEvent**s and does not list **Conversation**s.
- [x] Headless hub tests cover boot from cache, **Context** filtering, and the unchanged palette, with no browser and no tokens on disk.
