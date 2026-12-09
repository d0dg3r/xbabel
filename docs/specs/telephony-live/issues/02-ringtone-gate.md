# 02: Ringtone follows the switch and Quiet Hours

**What to build:** A ringing **Call** plays one short tone built into the **Hub**, on the saved speaker. The tone stays silent when the **Hub**-wide notification sound is off, and when Quiet Hours for the active **Context** apply. Mute, Answer, and Hangup still dispatch on a ringing or active **Call** during that silence. This slice reads the notification-sound switch from the reference-surfaces work. It does not add a second switch.

**Blocked by:** [call-tones 01](../../call-tones/issues/01-hub-sound-path-and-ringtone.md). It closes together with that ticket.

**Touches:** `crates/xbabel-app/src/controller/chats/call_from_chat.rs`, `crates/xbabel-app/src/controller/chats/mod.rs`

**Status:** done

- [x] The **Hub** plays one built-in ringtone on the saved speaker while a **Call** is ringing, the **Hub**-wide notification sound is on, and Quiet Hours for the active **Context** do not apply.
- [x] The ringtone stays silent when that notification sound is off. Quiet Hours and the saved speaker stay as they were.
- [x] The ringtone stays silent when Quiet Hours for the active **Context** apply. The notification sound switch stays as it was.
- [x] Mute, Answer, and Hangup still dispatch while the ringtone is silent and a **Call** is ringing or active.
- [x] Headless test on `HubController` for each checkbox above.

## Comments

- 2026-12-08: Reopened. The **Hub** computes the **Ringtone** but nothing plays it; only headless tests covered the first checkbox. It closes with [call-tones](../../call-tones/spec.md) ticket 01, after a person hears the **Ringtone** on a saved headset ([ADR-0035](../../../adr/0035-the-hub-plays-call-tones.md)).
- 2026-12-09: Closed with [call-tones 01](../../call-tones/issues/01-hub-sound-path-and-ringtone.md): the **Hub** plays the **Ringtone** on the saved speaker (headless tests in `controller/call_tones/tests.rs`), and a person heard it on a headset.
