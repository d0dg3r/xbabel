# 01: One Call end

**What to build:** Hanging up and a remote end leave the **Call** the same way. A **MeetingStage** that took a quiet incoming **Call** while it had borrowed the **Session** no longer shows that **Call**. When the stage had not borrowed the **Session**, it returns to the Teams client. The Hub window comes back as it does today. **Presence** from before the **Call** returns. Call history gains one finished row, and its filter still separates open and finished rows. The tray, the hotkeys, and the **Presence** picker keep working.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/controller/call_history.rs`, `crates/xbabel-app/src/controller/stage.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** ready-for-agent

- [ ] The **Call** end sequence clears the same fields on hangup and on `CallEvent::State(Ended)`, including the flag a **MeetingStage** reads. **Session** use, the window after the **Call**, and the **Presence** saved around the banner move with that sequence.
- [ ] The **Hub** **MeetingStage** only reads that flag. It does not become a **Call**.
- [ ] History records one finished row for either end. The filter still separates open and finished rows. History does not clear **Call** fields.
- [ ] The tray, the hotkeys, and the **Presence** picker still read the **Call**. They are not a new module.
- [ ] Headless test on the **Call** module for the end sequence, and on `HubController` for the **MeetingStage** flag and the history row. No window.
