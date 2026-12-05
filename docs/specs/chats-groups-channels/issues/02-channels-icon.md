# 02: Channels icon

**What to build:** Channels is its own rail icon after Groups. It lists **Channel**s only, with title, **Account** badge, latest line, and unread count. **Channel** rows and the «Kanäle» heading leave the Chats and Groups panes. The hover name is «Kanäle» / «Channels», the glyph is hash, and the shortcut is 5, with **Calls**, Drafts, and **Settings** on 6, 7, and 8. The badge is the sum of **Channel** unread counts in the active **Context**, absent at zero. The icon stays when that **Context** has no **Channel**, including Personal. The tray unread number still counts **Conversation**s and **Channel**s with a non-zero unread count across every **Context**.

**Blocked by:** 01 — Chats and Groups

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/controller/frame.rs`, `crates/xbabel-app/src/controller/startup.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/surface.rs`, `assets/icons/lucide/hash.svg`

**Status:** ready-for-agent

- [ ] The **Hub** rail inserts Channels after Groups, shortcut 5, hover «Kanäle» / «Channels», hash glyph. **Calls**, Drafts, and **Settings** become 6, 7, and 8.
- [ ] The Channels list shows **Channel** title, **Account** badge, latest line, and unread count. Chats and Groups show no **Channel** row and no «Kanäle» heading.
- [ ] The Channels badge sums **Channel** unread counts in the active **Context** and is absent at zero. The icon stays when the **Context** has no **Channel**.
- [ ] Storing Channels as the launch section reads back as Channels. A stored launch value the **Hub** does not know still opens Today.
- [ ] The tray unread number still counts **Conversation**s plus **Channel**s with a non-zero unread count, in every **Context**.
- [ ] Headless test on `HubController`. No window.
