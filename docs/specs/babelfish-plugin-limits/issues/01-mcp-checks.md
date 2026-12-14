# 01: MCP checks drafts, tools and frames

**What to build:** `create_draft` validates **Account**, **Context**, **Conversation** and event; only listed tools are dispatched; frames over 8 MiB are refused. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-babelfish/src/mcp.rs`

**Status:** done

- [x] `McpServer::create_draft`: an unknown **Account**, a **Context** that is not the **Account**'s, or a **Conversation** of another **Account** is refused.
- [x] `McpServer::create_draft`: a `ChatReply` without `conversation_id` and a `CalendarUpdate` with an unknown `event_id` are refused.
- [x] `McpServer::call_tool`: a tool name not in `tool_names()` is refused, and `tools/list` equals `tool_names()`.
- [x] `read_message`: a `Content-Length` over 8 MiB and a header line over 8 KiB fail.

## Comments

- 2026-12-14: RED: all five new tests in `mcp_checks.rs` (an unknown Account was stored, the old message for an unlisted tool, an 8 MiB frame read to the end). GREEN with `check_draft_target`, the allowlist ahead of the dispatch and the read limits. The old `mcp_create_draft` tests now carry a config with their Accounts, Conversations and event. A send name still says «forbidden».
