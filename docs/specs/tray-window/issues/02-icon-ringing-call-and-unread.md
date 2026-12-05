# 02: Icon for ringing, a Call, and unread

**What to build:** The tray icon is one xbabel glyph and stays visible for the whole run, including while idle and while the window is hidden. Ringing asks for attention and shows no call emblem. Dialing and a connected **Call** keep the glyph normally visible and add the call emblem. A **MeetingStage** alone leaves the glyph plain. The number counts **Conversation**s and **Channel**s with a non-zero unread count across every **Context**, including during **QuietHours**. It is absent at zero, the exact count from 1 through 99, and `99+` from 100. The tooltip is xbabel in either **InterfaceLanguage**.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/platform.rs`, `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/linux_tray.rs`

**Status:** ready-for-agent

- [ ] The **Hub** tray snapshot keeps the icon shown while idle, while the window is hidden, and while no **Call** is up. It names one xbabel glyph, not a presence glyph and not a separate call glyph.
- [ ] While a **Call** is ringing, the snapshot asks for attention and carries no call emblem. While a **Call** is dialing or connected, it carries the call emblem and does not ask for attention. A **MeetingStage** alone sets neither.
- [ ] The unread text counts **Conversation**s plus **Channel**s whose unread count is non-zero, in every **Context**. **QuietHours** leave that count in place. Zero shows no text, 1 through 99 show the count, and 100 or more shows `99+`. The tooltip is `xbabel` in German and in English.
- [ ] Headless test on `HubController` for each checkbox above. The test does not open a session bus.
