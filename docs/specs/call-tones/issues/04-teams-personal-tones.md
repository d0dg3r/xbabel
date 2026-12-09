# 04: Teams Personal tones

**What to build:** Teams Personal 1:1 **Call**s get the same **CallTone**s as Teams Org. Picture and sound of a Personal **Call** live in the Teams page window, and the **Provider** reports `Ringing` right after the **Call** is placed, without a remote signal. First, a person checks live whether the Teams page in that window plays its own ringback or end sound. If it plays a ringback, the **Hub** stays quiet for Personal outgoing progress; otherwise the **Hub** plays its ringback from `Ringing`. Busy tone and end tone come from the **Hub** either way, so far as the **Provider** reports the end kind. See [spec](../spec.md).

**Blocked by:** 02, 03

**Touches:** `crates/xbabel-app/src/controller/call_sounds.rs`, `crates/xbabel-teams/src/personal_call.rs` (only if the end kind is missing)

**Status:** ready-for-human

- [ ] **Manual, first:** A person places a Teams Personal 1:1 **Call** and notes under `## Comments` whether the Teams page window plays its own ringback, busy sound, or end sound, and on which speaker.
- [ ] According to that note, a Teams Personal **Provider** fixture reporting `Ringing` makes `HubController` ask for the ringback, or for no sound when the page plays its own. The decision is recorded in the [spec](../spec.md).
- [ ] A connected Personal **Call** that ends makes `HubController` ask for the end tone. If the note shows that the page plays its own end sound, that is noted in the spec as an open question; the spec keeps the end tone with the **Hub**.
- [ ] A Personal **Call** the other side declines reaches the **Hub** as `Declined`, and `HubController` asks for the busy tone. If the **Provider** cannot tell a declined **Call** from a normal end, that gap is noted here and in the spec, and the spec decides how Personal gets its busy tone before this checkbox closes.
- [ ] Personal tones play on the saved **HubCallDevices** speaker, even though the page window ignores that speaker. Tested on `HubController`.
- [ ] **Manual:** A person hears ringback (if the **Hub** plays it), busy tone, and end tone for a Teams Personal 1:1 **Call** on the saved headset, with no doubled tone. The result is noted under `## Comments`.

## Comments

- 2026-12-09: First manual observation (Hyprland, PipeWire 1.6.12, default sink and saved speaker are both the Arctis Pro Wireless headset). A second Teams Personal account in Firefox called the xbabel Teams Personal **Account** and was called back; PipeWire output streams were logged once a second.
  - The Teams Personal page (the headless Chromium of the **Account**) plays its own sounds: `Chromium | Playback` streams run while an incoming **Call** rings and while an outgoing **Call** dials and rings, and short ones around the end. They go to the default sink; whether the page would ignore a saved speaker that differs from the default could not be told on this setup.
  - The **Hub** plays at the same time: `pw-cat` streams on the headset during ringing and around the end of each **Call**. Ringback and **Ringtone** are therefore doubled today for Teams Personal.
  - Incoming: the **Call** rang, but Answer in xbabel brought up the page window and did not answer the **Call**. A connected incoming Personal **Call**, and so the end tone after hanging up in xbabel, could not be checked. Separate bug, not part of this ticket.
  - Outgoing, declined in Firefox: worked; the user heard nothing wrong. Which of the page and the **Hub** played the busy sound is not distinguishable from the log alone.
