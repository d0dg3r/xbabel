# 02: Apply once at Call start

**What to build:** When a **Call** becomes active, the **Hub** applies the saved **HubCallDevices** once: microphone, speaker, and camera. It does not apply them again while that **Call** stays up. A saved device that is absent from the list is applied as the system default for that role only; the other roles still take their saved devices, and the stored key remains. A device chosen in the **Call** lasts for that **Call** and does not change the saved **HubCallDevices**. The card keeps showing the saved choices.

**Blocked by:** 01: Call devices card

**Touches:** `crates/xbabel-app/src/controller/chats.rs`

**Status:** ready-for-agent

- [ ] The **Hub** applies the saved microphone, speaker, and camera once when a **Call** becomes active. A later moment in the same **Call** does not apply them again.
- [ ] A saved device absent from the list applies the system default for that role only. The other roles keep their saved devices. The stored key of the missing device remains.
- [ ] Choosing a device in the **Call** changes the live device for that **Call** and leaves the saved **HubCallDevices** unchanged. The card still reports the saved choices.
- [ ] Headless test on `HubController` for each checkbox above.
