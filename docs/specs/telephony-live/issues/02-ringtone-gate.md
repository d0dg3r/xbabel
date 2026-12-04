# 02: Ringtone follows the switch and Quiet Hours

**What to build:** A ringing **Call** plays one short tone built into the **Hub**, on the saved speaker. The tone stays silent when the **Hub**-wide notification sound is off, and when Quiet Hours for the active **Context** apply. Mute, Answer, and Hangup still dispatch on a ringing or active **Call** during that silence. This slice reads the notification-sound switch from the reference-surfaces work. It does not add a second switch.

**Blocked by:** None (can start immediately). Shares `chats.rs` with 01 and 03, so it runs one at a time with them.

**Touches:** `crates/xbabel-app/src/controller/chats.rs`

**Status:** ready-for-agent

- [ ] The **Hub** plays one built-in ringtone on the saved speaker while a **Call** is ringing, the **Hub**-wide notification sound is on, and Quiet Hours for the active **Context** do not apply.
- [ ] The ringtone stays silent when that notification sound is off. Quiet Hours and the saved speaker stay as they were.
- [ ] The ringtone stays silent when Quiet Hours for the active **Context** apply. The notification sound switch stays as it was.
- [ ] Mute, Answer, and Hangup still dispatch while the ringtone is silent and a **Call** is ringing or active.
- [ ] Headless test on `HubController` for each checkbox above.
