# 10: Today and the rail read the stream

**What to build:** **Today** lists unread **Conversation**s and does not list **Channel**s. A Group or a **MeetingChat** opens Groups. A Direct opens Chats. The rail badge is the unread sum of that icon's rows in the active **Context**, and it is absent at zero. The tray unread count still adds **Conversation**s and **Channel**s.

**Blocked by:** 09 — One prepared stream and one send.

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** ready-for-agent

- [ ] The **Hub** **Today** list is unread **Conversation**s. **Channel**s stay off that list. A row opens the icon the stream names: Group and **MeetingChat** open Groups, a Direct opens Chats.
- [ ] The **Hub** rail badge is the unread sum the stream reports for that icon in the active **Context**. Zero shows no badge. The tray still adds **Conversation**s and **Channel**s across every **Context**.
- [ ] The rail order stays the one `HubController::area_rail` already returns. This ticket does not insert, drop, or reorder a section.
- [ ] Headless test on `HubController` for **Today**, the badge, and the tray sum. No window.
