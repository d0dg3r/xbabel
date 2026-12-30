# 05: Drop the rail; overflow keeps the nine jobs

**What to build:** The nine-icon rail is gone. A visible **Today** target sits in the title bar. Calendar, Chats, Groups, Channels, **Personen**, Calls, Drafts, and Settings stay one step away from a title-bar overflow and from the **Command Palette**. Shortcuts `1`–`9` still open those jobs. The **Context** filter stays visible in the title bar.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/controller/frame.rs`, `crates/xbabel-app/src/controller/palette.rs`, `crates/xbabel-app/src/ui_palette.rs`

**Status:** ready-for-agent

- [ ] **Hub**: the nine-icon rail is not painted.
- [ ] **Hub**: `area_rail` membership on the integration tip is **Today**, Calendar, Chats, Groups, Channels, **Personen**, Calls, Drafts, Settings. Every one of those jobs stays reachable after the rail is gone.
- [ ] **Hub**: a visible **Today** target in the title bar opens **Today**. Shortcut `1` opens **Today**. The palette command for **Today** opens **Today**.
- [ ] **Hub**: the title-bar overflow opens Calendar, Chats, Groups, Channels, **Personen**, Calls, Drafts, and Settings.
- [ ] **Hub**: the **Command Palette** opens those same browse jobs.
- [ ] **Hub**: shortcuts `2`–`9` still open Calendar, Chats, Groups, Channels, **Personen**, Calls, Drafts, and Settings, in that order. The digits are ignored while a text input is focused.
- [ ] **Hub**: the **Context** filter stays visible in the title bar on every surface.
- [ ] Shell tests name `main.rs` and the title-bar chrome for the missing rail, the **Today** target, the overflow, the **Context** filter, and the shortcuts.
- [ ] `main.rs` is frozen: new chrome moves to the named sibling, and the file shrinks.
- [ ] Headless test at the seam each checkbox names.
