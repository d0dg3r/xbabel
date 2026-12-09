# 01: The Hub sound path, and the Ringtone sounds

**What to build:** The **Hub** gets one call-sound model that decides which sound plays: the **Ringtone**, a **CallTone**, or none. The computer seam the **DeviceCheck** uses ([ADR-0029](../../../adr/0029-computer-lists-call-devices.md)) learns to play a **Hub**-rendered sound on a speaker and to stop it. The PipeWire computer streams the sound to that speaker. The first sound through this path is the incoming **Ringtone**, which the **Hub** today computes and never plays ([telephony-live 02](../../telephony-live/issues/02-ringtone-gate.md)). The unread queued-ringtone value and its `allow(dead_code)` go away. See [spec](../spec.md) and [ADR-0035](../../../adr/0035-the-hub-plays-call-tones.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/call_sounds.rs` (new), `crates/xbabel-app/src/controller/hub_call_devices.rs`, `crates/xbabel-app/src/computer_call_devices.rs`, `crates/xbabel-app/src/controller/chats/call_from_chat.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-app/src/controller/chats/mod.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** done

- [x] While an incoming **Call** rings, the **Hub** notification sound is on, and **QuietHours** for the active **Context** do not apply, `HubController` asks the stand-in computer to play the **Ringtone** on the saved **HubCallDevices** speaker.
- [x] With no saved speaker, `HubController` asks for the **Ringtone** on the system default.
- [x] The **Ringtone** stops when the user answers, declines, or misses the **Call**, and when it is answered elsewhere or forwarded. No other sound follows. Tested on `HubController`.
- [x] With the **Hub** notification sound off, `HubController` asks for no sound. **QuietHours** and the saved speaker stay as they were.
- [x] While **QuietHours** for the active **Context** apply, `HubController` asks for no sound. The notification sound switch stays as it was.
- [x] Mute, Answer, and Hangup still dispatch while the **Ringtone** plays and while it is silenced. Tested on `HubController`.
- [x] When a **Call** rings during a **DeviceCheck**, the check releases its devices as [ADR-0029](../../../adr/0029-computer-lists-call-devices.md) says before `HubController` asks for the **Ringtone**. Tested on `HubController`.
- [x] The queued-ringtone value and its `allow(dead_code)` are gone from the **Hub** controller; `scripts/check-agent-guardrails.sh` stays green.
- [x] The PipeWire computer plays the **Hub**-rendered sound on the speaker key it is given and stops it on request. Its tests do not open a sound card.
- [x] **Manual:** A person hears the **Ringtone** on a headset saved in **HubCallDevices** when a Teams Org 1:1 **Call** comes in. It repeats while the **Call** rings, sounds different from the CEPT ringback, and stops on Answer. The result is noted under `## Comments` with date and setup. This check also closes telephony-live 02.

## Comments

- 2026-12-09: Every automated checkbox is green on `HubController` with a stand-in computer (`controller/call_tones/tests.rs`) and on the PipeWire computer with a recording player instead of `pw-cat` (`computer_call_devices.rs` tests). The **Manual** check is open; the ticket waits for a person with a headset. Steps:
  1. Plug in the headset. In xbabel, open Settings → Geräte, press refresh, and pick the headset as speaker under **HubCallDevices**.
  2. Make sure the **Hub** notification sound is on and that **QuietHours** for the Work **Context** do not apply right now.
  3. Leave the Geräte page (no **DeviceCheck** running). From a second Teams Org user, call your Teams Org **Account** 1:1.
  4. Listen on the headset: a short two-pitch trill (784/988 Hz, about 1 s) repeats every 3 s while the **Call** rings. It must not come out of the laptop speaker and must not sound like the steady 425 Hz CEPT ringback.
  5. Answer in xbabel: the trill stops at once and nothing else plays. Optionally repeat and let the caller hang up: the trill stops.
  6. While it rings, `pw-dump | rg pw-cat` (or `pw-top`) shows one `pw-cat` stream linked to the headset sink.
  7. Note the result here with date and setup (desktop, PipeWire version, headset), then tick the **Manual** box, set this ticket to `done`, and close telephony-live 02.
- 2026-12-09: Manual check passed. The user heard the **Ringtone** on the saved headset for an incoming Teams Org 1:1 **Call**; it repeated while ringing, differed from the ringback and stopped on Answer. This also closes telephony-live 02. Setup: Hyprland (Wayland), PipeWire 1.6.12, the user's saved headset in **HubCallDevices**.
