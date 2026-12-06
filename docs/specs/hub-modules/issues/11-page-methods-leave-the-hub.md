# 11: Page methods leave the Hub

**What to build:** The user still sees «Ältere Chats werden geladen…» while Teams Org walks older pages, and «Weitere laden…» for a provider that does not walk them. The Hub can no longer ask for a page number. Teams Org still walks inside its adapter. Slack, Matrix, Talk, and an IPC plugin stay one shot when they have no older pages. Reactions, a GIF, a scheduled message, typing, and a read receipt still work.

**Blocked by:** 08 — The Hub stops counting pages. 09 — One prepared stream and one send.

**Touches:** `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-teams/src/org_chat.rs`

**Status:** ready-for-agent

- [ ] **ChatProvider** no longer takes a page number from the **Hub**. The **Hub** asks for the conversation list, the open stream, and load-more.
- [ ] The Teams Org **ChatProvider** still walks `backwardLink` inside the adapter. The two archive lines from 08 stay. Slack, Matrix, Talk, and IPC stay one-shot when they have no older pages.
- [ ] Reactions, a GIF, a scheduled message, typing, and a read receipt stay on **ChatProvider**.
- [ ] Headless test on **ChatProvider** and on the Teams Org adapter. A **Hub** test shows the shell asks for the list, the open stream, and load-more, and does not pass a page number. No browser.
