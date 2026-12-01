# 03: Headless xbabel-app --mcp (Whitelist + create_draft)

**What to build:** `xbabel-app --mcp` speaks Content-Length stdio MCP with Spike-H tool names: whitelist reads + `create_draft` only; no send/call tools; drafts go to `DraftStore`.

**Blocked by:** 01

**Status:** done

- [x] `--mcp` runs without GPUI
- [x] `tools/list` matches whitelist; no `send_*` / call tools
- [x] `create_draft` persists a **DraftProposal**
- [x] Tool results never include tokens or keyring secrets
