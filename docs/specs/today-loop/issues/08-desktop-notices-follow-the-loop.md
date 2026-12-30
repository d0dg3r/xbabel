# 08: Desktop notices follow the loop

**What to build:** A desktop chat notice click opens the same focused stream as the **Today** row. A reminder notice click opens **Today** and that **UnifiedEvent**. A **Call** notice does not change section. **QuietHours** stay as they are.

**Blocked by:** 04 Open a Today reply into the focused stream

**Touches:** `crates/xbabel-app/src/hub_tick.rs`, `crates/xbabel-app/src/ui_stage.rs`, `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/linux_tray.rs`

**Status:** ready-for-agent

- [ ] **Hub**: a desktop chat notice click opens the same focused stream as the **Today** row, with the companion, and does not dump the user into Chats.
- [ ] **Hub**: a reminder notice click opens **Today** and that **UnifiedEvent**.
- [ ] **Hub**: a **Call** notice does not change section. The ring stays a banner.
- [ ] **Hub**: **QuietHours** stay as they are. This ticket does not change notice policy beyond the click targets above.
- [ ] Shell tests name the notice click path in the shell that calls the **Hub**.
- [ ] Headless test at the seam each checkbox names.
