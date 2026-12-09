# 04: Teams Personal tones

**What to build:** Teams Personal 1:1 **Call**s get the same **CallTone**s as Teams Org. Picture and sound of a Personal **Call** live in the Teams page window, and the **Provider** reports `Ringing` right after the **Call** is placed, without a remote signal. First, a person checks live whether the Teams page in that window plays its own ringback or end sound. If it plays a ringback, the **Hub** stays quiet for Personal outgoing progress; otherwise the **Hub** plays its ringback from `Ringing`. Busy tone and end tone come from the **Hub** either way, so far as the **Provider** reports the end kind. See [spec](../spec.md).

**Blocked by:** 02, 03

**Touches:** `crates/xbabel-app/src/controller/call_sounds.rs`, `crates/xbabel-teams/src/personal_call.rs` (only if the end kind is missing)

**Status:** ready-for-human

- [x] **Manual, first:** A person places a Teams Personal 1:1 **Call** and notes under `## Comments` whether the Teams page window plays its own ringback, busy sound, or end sound, and on which speaker. Noted 2026-12-09 (two observations below): the page plays its own **Ringtone**, ringback, and a short end sound on the default sink; its busy sound could not be told apart from the **Hub**'s.
- [x] According to that note, a Teams Personal **Provider** fixture reporting `Ringing` makes `HubController` ask for the ringback, or for no sound when the page plays its own. The decision is recorded in the [spec](../spec.md). Decision: no ringback, and no **Ringtone** for a ringing incoming Personal **Call** either (`a_ringing_outgoing_teams_personal_call_asks_for_no_ringback`, `a_ringing_incoming_teams_personal_call_asks_for_no_sound`).
- [x] A connected Personal **Call** that ends makes `HubController` ask for the end tone. If the note shows that the page plays its own end sound, that is noted in the spec as an open question; the spec keeps the end tone with the **Hub**. (`a_connected_teams_personal_call_that_ends_asks_for_the_end_tone_on_the_saved_speaker`; the page's end sound is the spec's open question.)
- [ ] A Personal **Call** the other side declines reaches the **Hub** as `Declined`, and `HubController` asks for the busy tone. If the **Provider** cannot tell a declined **Call** from a normal end, that gap is noted here and in the spec, and the spec decides how Personal gets its busy tone before this checkbox closes. **Gap (2026-12-09):** the Personal **Provider** (`personal_call.rs`) emits no `CallEndKind`; a page **Call** that ends before it connects reaches the **Hub** only as an end, so the **Hub** plays no busy tone for Personal. Recorded in the spec as open; not decided yet.
- [x] Personal tones play on the saved **HubCallDevices** speaker, even though the page window ignores that speaker. Tested on `HubController`. After the decision the **Hub**'s Personal tone is the end tone; the end-tone test checks the saved speaker.
- [ ] **Manual:** A person hears ringback (if the **Hub** plays it), busy tone, and end tone for a Teams Personal 1:1 **Call** on the saved headset, with no doubled tone. The result is noted under `## Comments`.

## Comments

- 2026-12-09: First manual observation (Hyprland, PipeWire 1.6.12, default sink and saved speaker are both the Arctis Pro Wireless headset). A second Teams Personal account in Firefox called the xbabel Teams Personal **Account** and was called back; PipeWire output streams were logged once a second.
  - The Teams Personal page (the headless Chromium of the **Account**) plays its own sounds: `Chromium | Playback` streams run while an incoming **Call** rings and while an outgoing **Call** dials and rings, and short ones around the end. They go to the default sink; whether the page would ignore a saved speaker that differs from the default could not be told on this setup.
  - The **Hub** plays at the same time: `pw-cat` streams on the headset during ringing and around the end of each **Call**. Ringback and **Ringtone** are therefore doubled today for Teams Personal.
  - Incoming: the **Call** rang, but Answer in xbabel brought up the page window and did not answer the **Call**. A connected incoming Personal **Call**, and so the end tone after hanging up in xbabel, could not be checked. Separate bug, not part of this ticket.
  - Outgoing, declined in Firefox: worked; the user heard nothing wrong. Which of the page and the **Hub** played the busy sound is not distinguishable from the log alone.
- 2026-12-09 23:44: Second manual observation (same setup; Firefox called the xbabel Teams Personal **Account**; PipeWire stream log; default sink and saved speaker are both the Arctis headset).
  - While the incoming Personal **Call** rang, the page's `Chromium | Playback` stream and the **Hub**'s `pw-cat` **Ringtone** ran together. The user heard both («beide höre ich»).
  - At the end of a connected Personal **Call**, a short `Chromium | Playback` stream and the **Hub**'s `pw-cat` end tone ran together as well.
  - Together with the first observation (the page plays its own ringback while an outgoing **Call** rings, doubled by the **Hub**), the user approved: for Teams Personal the page plays **Ringtone** and ringback, the **Hub** asks for no sound while a Personal **Call** rings, incoming or outgoing. Implemented on `feat/call-tones-personal`. The **Hub** keeps the end tone; the page's own end sound is an open question in the spec. The busy tone has a gap (no `CallEndKind` from the Personal **Provider**), see the checkbox above.
