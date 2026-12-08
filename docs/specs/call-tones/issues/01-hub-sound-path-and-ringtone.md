# 01: The Hub sound path, and the Ringtone sounds

**What to build:** The **Hub** gets one call-sound model that decides which sound plays: the **Ringtone**, a **CallTone**, or none. The computer seam the **DeviceCheck** uses ([ADR-0029](../../../adr/0029-computer-lists-call-devices.md)) learns to play a **Hub**-rendered sound on a speaker and to stop it. The PipeWire computer streams the sound to that speaker. The first sound through this path is the incoming **Ringtone**, which the **Hub** today computes and never plays ([telephony-live 02](../../telephony-live/issues/02-ringtone-gate.md)). The unread queued-ringtone value and its `allow(dead_code)` go away. See [spec](../spec.md) and [ADR-0034](../../../adr/0034-the-hub-plays-call-tones.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/call_tones.rs` (new), `crates/xbabel-app/src/controller/hub_call_devices.rs`, `crates/xbabel-app/src/computer_call_devices.rs`, `crates/xbabel-app/src/controller/chats/call_from_chat.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-app/src/controller/chats/mod.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** ready-for-agent

- [ ] While an incoming **Call** rings, the **Hub** notification sound is on, and **QuietHours** for the active **Context** do not apply, `HubController` asks the stand-in computer to play the **Ringtone** on the saved **HubCallDevices** speaker.
- [ ] With no saved speaker, `HubController` asks for the **Ringtone** on the system default.
- [ ] The **Ringtone** stops when the user answers, declines, or misses the **Call**, and when it is answered elsewhere or forwarded. No other sound follows. Tested on `HubController`.
- [ ] With the **Hub** notification sound off, `HubController` asks for no sound. **QuietHours** and the saved speaker stay as they were.
- [ ] While **QuietHours** for the active **Context** apply, `HubController` asks for no sound. The notification sound switch stays as it was.
- [ ] Mute, Answer, and Hangup still dispatch while the **Ringtone** plays and while it is silenced. Tested on `HubController`.
- [ ] When a **Call** rings during a **DeviceCheck**, the check releases its devices as [ADR-0029](../../../adr/0029-computer-lists-call-devices.md) says before `HubController` asks for the **Ringtone**. Tested on `HubController`.
- [ ] The queued-ringtone value and its `allow(dead_code)` are gone from the **Hub** controller; `scripts/check-agent-guardrails.sh` stays green.
- [ ] The PipeWire computer plays the **Hub**-rendered sound on the speaker key it is given and stops it on request. Its tests do not open a sound card.
- [ ] **Manual:** A person hears the **Ringtone** on a headset saved in **HubCallDevices** when a Teams Org 1:1 **Call** comes in. It repeats while the **Call** rings, sounds different from the CEPT ringback, and stops on Answer. The result is noted under `## Comments` with date and setup. This check also closes telephony-live 02.
