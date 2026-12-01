# 01: DraftProposal erweitern + DraftStore (SQLite)

**What to build:** Extended **DraftProposal** (`kind`, `context_id`, calendar fields) and a SQLite-backed `DraftStore` that can create, list-by-**Context**, and discard drafts in `hub.sqlite`.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] `DraftProposal` supports `ChatReply` | `CalendarCreate` | `CalendarUpdate` plus `context_id`
- [ ] `DraftStore` persists drafts across reopen of the same DB
- [ ] List filters by **Context**; discard removes the row
- [ ] Tests at the `DraftStore` seam (no MCP/UI yet)
