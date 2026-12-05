# 01: Hide the Hub window from the tray

**What to build:** A left click shows and raises the **Hub** window when it is not the focused window, and hides it when it is. The window close control hides the same way. A hidden window leaves the process, a **Call**, and a **MeetingStage** running. A middle click does nothing. A right click opens the menu and does not show or hide. Show and hide leave the **Hub** section where it is. The **Hub** still starts with the window visible. Mute, Answer, and Hangup stay the only global shortcuts.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/platform.rs`, `crates/xbabel-app/src/linux_tray.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] The pointer decision the shell calls hides on a focused left click and on the close control, and shows on any other left click. The **Hub** section stays unchanged, and a **Call** or **MeetingStage** stays up.
- [ ] A middle click does nothing. A right click is the menu and does not show or hide the window.
- [ ] The **Hub** starts with the window visible. The shortcuts stay Mute, Answer, and Hangup, and `Ctrl+K` stays unbound.
- [ ] Headless test on `HubController` and on that pointer decision. The test does not open a window or a session bus.
