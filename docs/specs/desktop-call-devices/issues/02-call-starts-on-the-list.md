# 02: Call starts on that list

**What to build:** The **Call** picker shows the same computer list as Geräte, with the same names. When a **Call** becomes active, the **Hub** applies the saved **HubCallDevices** once. A SIP **Call** uses the saved microphone and speaker and does not open the camera. A native Teams **Call**, including a Teams Org meeting, uses the microphone, the speaker, and the camera. A **MeetingStage** uses none of them. A missing saved device applies the system default for that role only. A choice during the **Call** lasts for that **Call** and leaves the saved **HubCallDevices** unchanged. The Geräte page keeps showing the saved choices.

**Blocked by:** 01 — Computer lists devices on Geräte.

**Touches:** `crates/xbabel-app/src/controller/hub_call_devices.rs`, `crates/xbabel-app/src/controller/chats.rs`

**Status:** done

- [x] When a **Call** becomes active, the **Call** picker shows the same devices and the same names as Geräte.
- [x] A SIP **Call** applies the saved microphone and speaker once and does not open the camera. A later moment in that **Call** does not apply them again.
- [x] A native Teams **Call** applies the saved microphone, speaker, and camera once. A Teams Org meeting, which is a **Call**, does the same.
- [x] A **MeetingStage** applies none of the three.
- [x] A missing saved microphone applies the system default for that role only. The stored key remains. The saved speaker stays.
- [x] A choice in the **Call** changes the live device for that **Call** and leaves **HubCallDevices** unchanged. Geräte still reports the saved choices.
- [x] Headless test on `HubController` for each checkbox above.
