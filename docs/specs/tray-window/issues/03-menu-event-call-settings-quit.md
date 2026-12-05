# 03: Menu for the event, the Call, Settings, and Quit

**What to build:** The tray menu lists the next joinable **UnifiedEvent** only when the **Today** slot is that event, using the event title. Choosing it shows the window, opens **Today**, and selects that event, without joining. The row is absent while a **Call** or a **MeetingStage** owns the slot. **Call** rows match the **Hub**: Answer and Reject while ringing, Hangup while dialing, Mute and Hangup while connected, and absent otherwise. Those actions drive the same controls as the **Hub** surface and leave the window as it is. **Settings** is always present, shows the window, and opens **Settings**. Quit is always last, labelled Beenden or Quit, and ends the process at once with no confirmation, including during a **Call**. A separator sits above **Settings** only when a row stands above it. There is no Open row, no sign-out, and no notification list. **Settings** gains no switch for starting hidden or for closing to quit.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/controller/interface_language.rs`, `crates/xbabel-app/src/linux_tray.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] The **Hub** tray menu includes the **UnifiedEvent** row only when the **Today** slot is that event. Choosing it sets **Today**, selects that event, and asks the shell to show the window. It does not join. The row is absent while a **Call** or a **MeetingStage** owns the slot.
- [ ] While a **Call** is ringing the menu offers Answer then Reject. While it is dialing, only Hangup. While it is connected, Mute then Hangup. Any other **Call** state offers none. Choosing one hits the same **Hub** control as the in-app surface and does not ask the shell to show or hide.
- [ ] **Settings** is always present, uses the **Hub**'s existing **Settings** label, opens **Settings**, and asks the shell to show the window. Quit is always last, labelled Beenden while German is active and Quit while English is active. Choosing Quit asks the shell to end the process, with no confirmation and no hide. The separator is present only when a row precedes **Settings**.
- [ ] The menu has no Open row, no sign-out, and no notification list. The **Settings** catalog keeps its existing fields and gains no switch for starting hidden or for closing to quit.
- [ ] Headless test on `HubController` for each checkbox above. The test does not exit the process and does not open a session bus.
