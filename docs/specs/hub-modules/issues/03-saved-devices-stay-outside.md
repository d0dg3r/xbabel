# 03: Saved devices stay outside the Call

**What to build:** A **Call** starts once on the saved **HubCallDevices**. A microphone, speaker, or camera choice during the **Call** lasts for that **Call** only. **Settings** still shows the saved devices. A **MeetingStage** keeps the provider's own devices. **DeviceCheck** stays a check of the saved devices and is not a **Call**.

**Blocked by:** 01 — One Call end.

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/controller/hub_call_devices.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] The **Call** applies the saved **HubCallDevices** once at start and owns the in-call choice. That choice does not replace the saved devices.
- [ ] The **Hub** Geräte card in `ui_settings.rs` still shows the saved microphone, speaker, and camera. A **MeetingStage** does not take those devices. **DeviceCheck** stays a check, not a **Call**.
- [ ] Headless test on `HubController` for the saved card versus the in-call choice, and on the **Call** module for the one-shot apply. No window. No sound card.
