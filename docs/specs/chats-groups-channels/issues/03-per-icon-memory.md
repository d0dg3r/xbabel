# 03: Per-icon memory

**What to build:** Each of Chats, Groups, and Channels remembers the **Conversation** or **Channel** last opened there, and its own filter. Chats and Groups each keep their own triage (All, Unread, Mentions) and their own counts. Channels has a filter and no triage. Switching icons does not carry another icon's filter or triage, and hides the other icon's open **Conversation** or **Channel**. A **Context** change hides a row that falls outside the filter and keeps the memory. The message stream is empty while that row is hidden, and shows it again when the **Context** includes it. The pane heading and the filter placeholder name the list.

**Blocked by:** 02 — Channels icon

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/ui_calendar.rs`

**Status:** ready-for-agent

- [ ] The **Hub** restores the **Conversation** or **Channel** last opened on the active icon, and hides it while another of the three icons is active.
- [ ] Chats and Groups keep separate triage tabs and counts. Channels has its own filter text and no triage. A switch leaves the other icon's filter and triage in place.
- [ ] The heading and the filter placeholder name Chats, Groups, or Channels in the active **InterfaceLanguage**.
- [ ] A **Context** change hides a remembered row that is outside the filter, leaves the message stream empty, and shows that row again when the **Context** includes it.
- [ ] Headless test on `HubController`. No window.
