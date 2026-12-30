# 01: Fresh start opens Today

**What to build:** A fresh **Hub** start opens **Today**, even when Settings still stores another launch section. Tray restore shows the surface that was hidden. A **Context** switch keeps the open surface.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/controller/startup.rs`, `crates/xbabel-app/src/controller/chats/hub_tray.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`

**Status:** ready-for-agent

- [ ] **Hub**: a fresh start sets the section to **Today**.
- [ ] **Hub**: a stored launch section of Groups, Chats, Channels, Calendar, **Personen**, Calls, Drafts, or Settings is ignored on that fresh start; the section is **Today**.
- [ ] **Hub**: the stored launch-section value itself stays stored. Settings may keep or drop the launch-section control; the next fresh start is still **Today**.
- [ ] **Hub**: hiding the window and restoring it from the tray shows the surface that was hidden, including Chats. Restore does not force **Today**.
- [ ] **Hub**: switching **Context** among All, Work, and Personal keeps the open section.
- [ ] Headless test on `HubController` for boot, stored launch section, tray restore, and **Context** switch. No window.
- [ ] If Settings still paints the launch-section control, a shell test names that Settings view and `main.rs` wiring; the control may remain, and a fresh start still opens **Today**.
