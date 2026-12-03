# 03: Provider facade `teams_engine`

**What to build:** The Teams **Provider** re-export facade is named `teams_engine` and still exposes `session`, `chatsvc`, and `calling`. Existing **Provider** / Org **Call** behaviour covered by current headless tests stays green (including share-label mapping where already locked). No new **Hub** Call UI in this ticket.

**Blocked by:** 02 (Workspace resolves in-tree only)

**Status:** ready-for-agent

- [ ] Provider: The public facade module is `teams_engine` and re-exports the three library crates.
- [ ] Provider: Existing org-call / library **Provider** behaviour tests that already lock Hub-facing contracts remain green after the rename.
- [ ] Headless test at the Provider seam each checkbox names (no HubController-only checkbox required unless a Hub import breaks).
