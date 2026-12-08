# 03: Busy tone and end tone

**What to build:** An outgoing **Call** that never connects and ends as declined, unavailable, or unanswered plays the busy tone (425 Hz, 0.5 s on, 0.5 s off, three cycles). An outgoing **Call** the user cancels stays silent. Every connected **Call** that ends, whoever hung up and for whatever reason, plays the end tone (three short 425 Hz pips). The end tone plays on the speaker chosen during the **Call**, if the user switched. A new **Call** stops a tone that is still playing. Today the Teams Org mapping ends a placed or connected **Call** with a bare `CallState::Ended`, so the **Provider** contract first gains its `CallEndKind`. See [spec](../spec.md).

**Blocked by:** 01. Shares `call_tones.rs` and `call_media.rs` with 02, so it runs after 02.

**Touches:** `crates/xbabel-app/src/controller/call_tones.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-core/src/domain.rs`, the Teams Org call mapping (`crates/xbabel-teams/src/org_call.rs` is frozen at its ceiling, so new mapping code goes in a sibling module)

**Status:** ready-for-agent

- [ ] Teams **Provider**: each engine end reason of a placed or connected **Call** reaches the **Hub** as its `CallEndKind`. The test drives the real Teams Org call mapping in the new test file beside the frozen `org_call` tests.
- [ ] An outgoing **Call** that ends before connecting with `Declined`, `Unavailable`, or `NoAnswer` makes `HubController` ask for the busy tone, three cycles, on the **Call**'s speaker.
- [ ] An outgoing **Call** that ends before connecting with `Cancelled` makes `HubController` ask for no sound.
- [ ] A connected **Call** that ends with `Normal`, whichever side hung up, makes `HubController` ask for the end tone.
- [ ] A connected **Call** that ends with `MediaError` or any other end kind makes `HubController` ask for the end tone.
- [ ] Leaving a connected Teams Org meeting makes `HubController` ask for the end tone.
- [ ] After the user switches the speaker during a **Call**, the end tone goes to that speaker. The saved **HubCallDevices** speaker stays as it was. Tested on `HubController`.
- [ ] With the **Hub** notification sound off, with **QuietHours** applying, and with both at once, busy tone and end tone still play. Tested on `HubController`.
- [ ] Placing or receiving a new **Call** while a busy tone or end tone plays stops that tone first. Tested on `HubController`.
- [ ] An incoming **Call** that ends without being answered asks for no busy tone and no end tone. Tested on `HubController`.
- [ ] While a **DeviceCheck** runs and no **Call** exists, `HubController` asks for no **CallTone**. Tested on `HubController`.
- [ ] **Manual:** A person hears the busy tone when a Teams Org 1:1 **Call** is declined, and the end tone when a connected one is hung up from each side, on the saved headset. The result is noted under `## Comments`.
