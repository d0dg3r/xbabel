# 07: ChatProvider answers for the whole list

**What to build:** The conversation list, the open stream, and load-more can be asked without a page number. The lists the user already sees stay the same. «Ältere Chats werden geladen…» and «Weitere laden…» stay as they are. Teams Org can answer the new questions. Slack, Matrix, Talk, and an IPC plugin stay one shot when they have no older pages. The old page methods still answer.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-teams/src/org_chat.rs`

**Status:** ready-for-agent

- [ ] **ChatProvider** answers for the conversation list, the open stream, and load-more without a page number. The existing page methods still answer.
- [ ] The Teams Org **ChatProvider** can serve those answers. The Org walk stays inside that adapter. Slack, Matrix, Talk, and IPC stay one-shot when they have no older pages.
- [ ] Reactions, a GIF, a scheduled message, typing, and a read receipt stay on **ChatProvider**.
- [ ] Headless test on **ChatProvider** and on the Teams Org adapter. The test does not drive a page number through the **Hub**. No browser.
