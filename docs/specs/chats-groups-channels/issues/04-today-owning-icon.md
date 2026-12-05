# 04: Today opens the owning icon

**What to build:** **Today** lists at most five unread **Conversation**s from Chats and Groups, and no **Channel**s. «Alle Chats» is gone, including when more than five unread **Conversation**s exist. A row opens that **Conversation** and activates the icon that owns its kind.

**Blocked by:** 02 — Channels icon

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/ui_calendar.rs`

**Status:** ready-for-agent

- [ ] The **Hub** **Today** unread column lists Direct, bot, Group, and **MeetingChat** with a non-zero unread count, skips **Channel**s, and keeps at most five rows.
- [ ] «Alle Chats» is absent when more than five unread **Conversation**s exist.
- [ ] Opening a **Today** row selects that **Conversation** and the icon that owns its kind: Chats for Direct and bot, Groups for Group and **MeetingChat**.
- [ ] Headless test on `HubController`. No window.
