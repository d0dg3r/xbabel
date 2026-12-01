# 02: Plugin conversations in unified inbox

**What to build:** Plugin `chat.list_conversations` results merge into `visible_conversations` with **Context** filter beside Teams/Matrix.

**Blocked by:** 01 — Fake transport + IpcChatProvider

**Status:** done

- [x] Refresh from `IpcChatProvider` upserts summaries into the cache.
- [x] Context filter hides plugin chats outside Work/Personal/All as configured.
- [x] RPC list errors leave existing rows (including other accounts) intact.
