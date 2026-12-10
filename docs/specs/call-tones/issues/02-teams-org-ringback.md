# 02: Teams Org ringback

**What to build:** When the user places a Teams Org **Call** and the other side rings, the **Hub** plays the ringback (425 Hz, 1 s on, 4 s off) on the **Call**'s speaker until the **Call** connects or ends. The ringback starts on `Ringing`, not on `Calling`. The Teams engine withholds `Ringing` when the provisional answer says `noRingBack`, so in that case the **Hub** stays quiet without a new contract value. A meeting sends no progress and gets no ringback. See [spec](../spec.md).

**Blocked by:** 01. Shares `call_sounds.rs` and `call_media.rs` with 03, so they run one at a time.

**Touches:** `crates/xbabel-app/src/controller/call_sounds.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`

**Status:** done

- [x] After a Teams Org **Provider** fixture reports `Calling`, `HubController` asks for no sound.
- [x] After it reports `Ringing`, `HubController` asks the stand-in computer for the ringback on the saved **HubCallDevices** speaker, before the **Call** connects.
- [x] The ringback stops when the **Call** connects. Tested on `HubController`.
- [x] The ringback stops when the **Call** ends before it connects. Tested on `HubController`; the sound after that end belongs to ticket 03.
- [x] With the **Hub** notification sound off, with **QuietHours** applying, and with both at once, the ringback still plays. Tested on `HubController`.
- [x] A Teams Org meeting join asks for no ringback. Tested on `HubController`.
- [x] Teams **Provider**: an engine `Reconnecting` on a connected **Call** maps to `CallState::Connected` and no end, so `HubController` asks for no sound. The test drives the real Teams Org call mapping in the new test file beside the frozen `org_call` tests.
- [x] Teams **Provider**: an engine provisional answer with `noRingBack` yields no `CallProgress::Ringing` from the Teams Org call mapping. The test goes in a new test file beside the frozen `org_call` tests. The engine already behaves this way, so it is a characterization test: it pins the behaviour and is green on arrival.
- [x] **Manual:** A person places a Teams Org 1:1 **Call** to a second account and hears the ringback on the saved headset until the other side answers. The result is noted under `## Comments`.

## Comments

- 2026-12-09: Every automated checkbox is green. The **Hub** checkboxes drive `HubController` with a stand-in computer and the real Teams Org call mapping (`map_call_update` through `LiveTeamsEvent::Call`, as the live bridge does) in `controller/call_tones/tests.rs`. The **Provider** checkboxes live in the new `crates/xbabel-teams/tests/org_call_tone_signals.rs`. The `noRingBack` test is a characterization test and was green once it compiled: the engine's provisional-answer decision moved from the private signaling loop into `MediaAnswer::ring_progress` without a behaviour change, so the test drives the real engine code. The **Manual** check is open; the ticket waits for a person with a headset. Steps:
  1. Plug in the headset. In xbabel, open Settings → Geräte, press refresh, and pick the headset as speaker under **HubCallDevices**.
  2. Leave the Geräte page (no **DeviceCheck** running). Optional: turn the **Hub** notification sound off; the ringback must play anyway.
  3. From your Teams Org **Account** in xbabel, place a 1:1 audio **Call** to a second Teams Org user who is signed in and does not answer at once.
  4. While the banner says «wählt», listen: silence. As soon as it says «klingelt», a steady 425 Hz tone plays on the headset for 1 s, then 4 s quiet, and repeats. It must not come out of the laptop speaker and must not sound like the two-pitch **Ringtone** trill.
  5. Let the second user answer: the ringback stops at once and you hear their first word. Repeat once and let the second user decline: the ringback stops (what plays after that end is ticket 03).
  6. While it rings, `pw-dump | rg pw-cat` (or `pw-top`) shows one `pw-cat` stream linked to the headset sink.
  7. If Teams sends `noRingBack` for the callee (for example a PSTN-forwarded user), the **Hub** stays quiet and the network's own ringback is the only one heard.
  8. Note the result here with date and setup (desktop, PipeWire version, headset), then tick the **Manual** box and set this ticket to `done`.
- 2026-12-09: Review fix: the engine sent `Ringing` for a `progress` callback even after a provisional answer had said `noRingBack`. The engine now remembers `noRingBack` for the rest of the outgoing **Call** (`trouter_events::OutgoingRinging`, used by the signaling loop for both callbacks). Test: `a_ringing_progress_after_a_no_ring_back_answer_yields_no_ringing` in `crates/xbabel-teams/tests/org_call_tone_signals.rs`. The ringback now also moves to the speaker the user switches to while the **Call** rings (`switching_the_speaker_while_the_teams_org_call_rings_moves_the_ringback_to_it`).
- 2026-12-09: Manual check passed. The user heard the ringback on the saved headset for an outgoing Teams Org 1:1 **Call** until the other side answered. Setup: Hyprland (Wayland), PipeWire 1.6.12, the user's saved headset in **HubCallDevices**.
- 2026-12-10: Superseded in part by [ticket 05](05-teams-org-ringback-without-early-media.md). The `noRingBack` checkbox above described the engine as it was; a federated callee rang in silence because the engine plays no early media. The engine now reports `Ringing` with or without `noRingBack`, and the two `noRingBack` tests were replaced in the same file. Step 7 of the manual steps no longer holds.
