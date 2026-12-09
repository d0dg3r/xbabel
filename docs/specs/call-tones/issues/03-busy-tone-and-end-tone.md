# 03: Busy tone and end tone

**What to build:** An outgoing **Call** that never connects and ends as declined, unavailable, unanswered, or failed plays the busy tone (425 Hz, 0.5 s on, 0.5 s off, three cycles). An outgoing **Call** the user cancels stays silent. Every connected **Call** that ends, whoever hung up and for whatever reason, plays the end tone (three short 425 Hz pips). The end tone plays on the speaker chosen during the **Call**, if the user switched. A new **Call** stops a tone that is still playing. Today the Teams Org mapping ends a placed or connected **Call** with a bare `CallState::Ended`, so the **Provider** contract first gains its `CallEndKind`. See [spec](../spec.md).

**Blocked by:** 01. Shares `call_sounds.rs` and `call_media.rs` with 02, so it runs after 02.

**Touches:** `crates/xbabel-app/src/controller/call_sounds.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-core/src/domain.rs`, the Teams Org call mapping (`crates/xbabel-teams/src/org_call.rs` is frozen at its ceiling, so new mapping code goes in a sibling module)

**Status:** done

- [x] Teams **Provider**: each engine end reason of a placed or connected **Call** reaches the **Hub** as its `CallEndKind`. The test drives the real Teams Org call mapping in the new test file beside the frozen `org_call` tests.
- [x] An outgoing **Call** that ends before connecting with `Declined`, `Unavailable`, `NoAnswer`, or `Other` (an engine `Failed` maps to `Other`) makes `HubController` ask for the busy tone, three cycles, on the **Call**'s speaker.
- [x] An outgoing **Call** that ends before connecting with `Cancelled` makes `HubController` ask for no sound.
- [x] A connected **Call** that ends with `Normal`, whichever side hung up, makes `HubController` ask for the end tone.
- [x] A connected **Call** that ends with `MediaError` or any other end kind makes `HubController` ask for the end tone.
- [x] Leaving a connected Teams Org meeting makes `HubController` ask for the end tone.
- [x] After the user switches the speaker during a **Call**, the end tone goes to that speaker. The saved **HubCallDevices** speaker stays as it was. Tested on `HubController`.
- [x] With the **Hub** notification sound off, with **QuietHours** applying, and with both at once, busy tone and end tone still play. Tested on `HubController`.
- [x] Placing or receiving a new **Call** while a busy tone or end tone plays stops that tone first. Tested on `HubController`.
- [x] An incoming **Call** that ends without being answered asks for no busy tone and no end tone. Tested on `HubController`.
- [x] While a **DeviceCheck** runs and no **Call** exists, `HubController` asks for no **CallTone**. Tested on `HubController`.
- [x] **Manual:** A person hears the busy tone when a Teams Org 1:1 **Call** is declined, and the end tone when a connected one is hung up from each side, on the saved headset. The result is noted under `## Comments`.

## Comments

- 2026-12-09: Every automated checkbox is green. The **Provider** contract gains `CallEvent::EndKind(CallEndKind)`, sent right before `State(CallState::Ended)`. The Teams Org mapping fills it from the engine end reason in the new sibling `crates/xbabel-teams/src/org_call/call_end.rs`: `Remote(kind)` passes the kind through, `LocalHangup` is `Normal`, `Cancelled` (left before connecting) is `Cancelled`, `Dropped` (media failed or reconnect timed out) is `MediaError`, `Failed` keeps its `Failed` message and is `Other`. Tests: `crates/xbabel-teams/tests/org_call_tone_signals.rs`. The **Hub** checkboxes drive `HubController` with the stand-in computer and the real Teams Org mapping in `controller/call_tones/tests/end_tones.rs`. The call-sound model remembers how far the **Call** got: a **Call** that was connected plays the end tone whatever the end kind (also when the user hangs up in the **Hub** before any end kind arrives), an outgoing **Call** that was still dialing plays the busy tone only for `Declined`, `Unavailable`, or `NoAnswer`, and an incoming ring plays nothing after it. Only the user's own speaker switch during the **Call** (`select_call_audio_output`) steers the tones; the **Hub** applying the saved **HubCallDevices** goes through `send_call_audio_output` and does not count as a switch. The gate tests, the new-**Call** tests, the unanswered-ring tests, and the **DeviceCheck** test were green on arrival: the model never consults the **Ringtone** gate for the sound after a **Call**, and clears that sound as soon as a **Call** exists. The **Manual** check is open; the ticket waits for a person with a headset. Steps:
  1. Plug in the headset. In xbabel, open Settings → Geräte, press refresh, and pick the headset as speaker under **HubCallDevices**. Leave the Geräte page (no **DeviceCheck** running).
  2. Busy tone: from your Teams Org **Account** in xbabel, place a 1:1 audio **Call** to a second Teams Org user and let that user decline. After the ringback stops, three 425 Hz beeps (0.5 s on, 0.5 s off) play once on the headset, not on the laptop speaker.
  3. Cancel: place the **Call** again and hang up yourself before the other side answers. Nothing plays after the ringback stops.
  4. End tone, other side: place the **Call**, let the second user answer, talk briefly, and let the second user hang up. Three short 425 Hz pips play once on the headset.
  5. End tone, your side: repeat and hang up in xbabel. The same three pips play once.
  6. Optional speaker switch: during a connected **Call**, switch the speaker in the **Call** cockpit to another output, then hang up. The pips play on the device you switched to; Settings → Geräte still shows the headset.
  7. Optional: start a new **Call** while the busy tone still plays; it stops at once.
  8. While a tone plays, `pw-dump | rg pw-cat` (or `pw-top`) shows one `pw-cat` stream linked to the headset sink.
  9. Note the result here with date and setup (desktop, PipeWire version, headset), then tick the **Manual** box and set this ticket to `done`.
- 2026-12-09: Review decision (user): an outgoing **Call** that ends before it ever connected with `Other`, which includes an engine `Failed` mapped to `Other`, plays the busy tone like `Declined`, `Unavailable`, and `NoAnswer`. `Cancelled` stays silent. The spec mapping table and story 6 say so. Test: `a_teams_org_call_that_fails_before_it_connects_asks_for_the_busy_tone` in `controller/call_sounds/tests/end_tones.rs` (the call-sound model is now `controller/call_sounds.rs`, struct `CallSounds`). The same review moved the ringback to the speaker the user switches to while the **Call** rings, and made the end kind and the speaker switch stay with their **Call** when the banner moves to another one.
- 2026-12-09: Manual check passed. The user heard the busy tone on a declined Teams Org 1:1 **Call** and the end tone when a connected one was hung up, on the saved headset. Setup: Hyprland (Wayland), PipeWire 1.6.12, the user's saved headset in **HubCallDevices**.
