# 04: DeviceCheck beside a Call and a failed role

**What to build:** A running **Call** refuses the **DeviceCheck** with «Die Geräte sind im Anruf» / "The devices are in the call". A **Call** that starts during the check ends the check and releases the devices before the **Call** applies **HubCallDevices**. A missing camera still runs the audio. A missing microphone and speaker still run the camera. No openable role does not start. A refused permission leaves that role on the system default, keeps the stored key, shows «Die Freigabe für Mikrofon oder Kamera fehlt» / "Microphone or camera permission is missing", and does not open that role. A busy role keeps the saved device, shows «Das Gerät wird bereits verwendet» / "The device is in use", and does not open that role. The other roles still run. Unplugging the chosen device keeps the check running, shows the saved name with «Nicht verbunden» / "Not connected", and uses the system default for that role. A new choice during the check saves and the check switches to it at once.

**Blocked by:** 02 — Call starts on that list. 03 — DeviceCheck on Geräte.

**Touches:** `crates/xbabel-app/src/controller/hub_call_devices.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] A running **Call** refuses the **DeviceCheck**. The sentence is «Die Geräte sind im Anruf» / "The devices are in the call". The check stays idle.
- [ ] A **Call** that becomes active while the check runs ends the check and releases the roles before the **Call** applies **HubCallDevices**.
- [ ] With no camera, the check opens the microphone and the speaker and leaves the camera closed.
- [ ] With no microphone and no speaker, the check opens the camera and leaves the audio closed.
- [ ] With no openable role, the check does not start.
- [ ] A refused permission leaves that role on the system default, keeps the stored key, shows «Die Freigabe für Mikrofon oder Kamera fehlt» / "Microphone or camera permission is missing", and does not open that role. The other roles run.
- [ ] A busy role keeps the saved device on the row, shows «Das Gerät wird bereits verwendet» / "The device is in use", and does not open that role. The other roles run.
- [ ] Unplugging the chosen device during the check keeps the check running, shows the saved name with «Nicht verbunden» / "Not connected", uses the system default for that role, and keeps the stored key.
- [ ] Choosing another microphone during the check saves it, and the check reports that microphone.
- [ ] `ui_settings.rs` shows the **Hub**'s **DeviceCheck** sentence on Geräte.
- [ ] Headless test on `HubController` for each checkbox above. The test does not open a sound card or a camera.
