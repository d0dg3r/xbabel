# 02: Slack conversations in unified inbox

**What to build:** Slack list results merge into `visible_conversations` with **Context** filter beside Teams/Matrix/plugins.

**Blocked by:** 01

**Status:** done

- [x] Refresh upserts Slack summaries into the cache.
- [x] Context filter hides Slack chats outside Work/Personal/All.
- [x] List errors leave existing rows intact.
- [x] Public channels filtered in `xbabel-slack` (`map_slack_conversation_kind`); private channels map to `ConversationKind::Group`.
- [x] Disabled Slack **Account**s are skipped on inbox refresh.
