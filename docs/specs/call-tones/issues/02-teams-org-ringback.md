# 02: Teams Org ringback

**What to build:** When the user places a Teams Org **Call** and the other side rings, the **Hub** plays the ringback (425 Hz, 1 s on, 4 s off) on the **Call**'s speaker until the **Call** connects or ends. The ringback starts on `Ringing`, not on `Calling`. The Teams engine withholds `Ringing` when the provisional answer says `noRingBack`, so in that case the **Hub** stays quiet without a new contract value. A meeting sends no progress and gets no ringback. See [spec](../spec.md).

**Blocked by:** 01. Shares `call_tones.rs` and `call_media.rs` with 03, so they run one at a time.

**Touches:** `crates/xbabel-app/src/controller/call_tones.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`

**Status:** ready-for-agent

- [ ] After a Teams Org **Provider** fixture reports `Calling`, `HubController` asks for no sound.
- [ ] After it reports `Ringing`, `HubController` asks the stand-in computer for the ringback on the saved **HubCallDevices** speaker, before the **Call** connects.
- [ ] The ringback stops when the **Call** connects. Tested on `HubController`.
- [ ] The ringback stops when the **Call** ends before it connects. Tested on `HubController`; the sound after that end belongs to ticket 03.
- [ ] With the **Hub** notification sound off, with **QuietHours** applying, and with both at once, the ringback still plays. Tested on `HubController`.
- [ ] A Teams Org meeting join asks for no ringback. Tested on `HubController`.
- [ ] Teams **Provider**: an engine `Reconnecting` on a connected **Call** maps to `CallState::Connected` and no end, so `HubController` asks for no sound. The test drives the real Teams Org call mapping in the new test file beside the frozen `org_call` tests.
- [ ] Teams **Provider**: an engine provisional answer with `noRingBack` yields no `CallProgress::Ringing` from the Teams Org call mapping. The test goes in a new test file beside the frozen `org_call` tests. The engine already behaves this way, so it is a characterization test: it pins the behaviour and is green on arrival.
- [ ] **Manual:** A person places a Teams Org 1:1 **Call** to a second account and hears the ringback on the saved headset until the other side answers. The result is noted under `## Comments`.
