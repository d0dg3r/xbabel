# 01: App frame, clean rail & full stage

**What to build:** The **Hub** gains a Teams-grade top bar (xbabel mark, centered `Ctrl+K` command trigger, segmented **Context** filter). The left rail drops «(soon)» / «(bald)» from `Chats` and `Calls`, shows the unread **Conversation** badge on `Chats`, pins **Settings** above a compact **Account**/source health summary, and the Calendar Inspector is hidden on **Settings**, `Chats`, `Calls`, and `Drafts` so **Settings** owns the full remaining window width.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] **Hub** exposes whether the Calendar Inspector is visible for the active section (`true` only on Calendar; `false` on **Settings**, Chats, Calls, Drafts; **Today** keeps its own inline inspector).
- [ ] **Hub** rail labels for Chats and Calls omit «(soon)» / «(bald)» in both **InterfaceLanguage**s, and Chats carries the unread **Conversation** count for the active **Context** when greater than zero.
- [ ] **Hub** exposes a rail health summary with configured **Account** count, source counts, and warning count.
- [ ] The shell draws the top bar and hides the Calendar Inspector wherever the **Hub** says it is invisible, so **Settings** headings and forms are not truncated.
