# 03: DeviceCheck on Geräte

**What to build:** «Geräteprüfung» / "Device check" on Geräte starts a **DeviceCheck** with no **Account** and no peer. The saved microphone plays, unprocessed, through the saved speaker, and the saved camera shows on the page under the camera row, following the saved mirror. The one **Call** stays free. While the microphone is playing to the speaker, the page reads «Das Mikrofon kann den Lautsprecher aufnehmen» / "The microphone can pick up the speaker". «Prüfung beenden» / "Stop check", and leaving Geräte, end the check, hide the picture, and release the devices without changing **HubCallDevices**. Noise suppression and music mode stay on the **Call**. Mikrofon, Lautsprecher, Kamera, Rauschunterdrückung, Music Mode, Spiegel, and «Geräte aktualisieren» stay on the page. The button label is not a search hit.

**Blocked by:** 01 — Computer lists devices on Geräte.

**Touches:** `crates/xbabel-app/src/controller/hub_call_devices.rs`, `crates/xbabel-app/src/ui_settings.rs`, `crates/xbabel-app/src/main.rs`

**Status:** done

- [x] The **Hub** starts a **DeviceCheck** with no **Account**. It reports the microphone playing to the speaker and the camera open, and the **Call** stays free.
- [x] The picture reports the saved mirror. Noise suppression and music mode stay on the **Call** and are not applied to the check.
- [x] While the microphone is playing to the speaker, the sentence is «Das Mikrofon kann den Lautsprecher aufnehmen» / "The microphone can pick up the speaker".
- [x] «Prüfung beenden» / "Stop check" ends the check, releases the roles, hides the picture, and leaves **HubCallDevices** unchanged.
- [x] Leaving Geräte ends the check and releases the roles.
- [x] Search for «Geräteprüfung» or "Device check" does not hit. Search for «Mikrofon» while German is active still opens Geräte and marks that row.
- [x] Mikrofon, Lautsprecher, Kamera, Rauschunterdrückung, Music Mode, Spiegel, and «Geräte aktualisieren» stay on the page.
- [x] `ui_settings.rs` draws «Geräteprüfung» and the picture from the **Hub** model. `main.rs` calls the **Hub** controller to start and stop the **DeviceCheck**. The test stays red until those files call the controller method.
- [x] Headless test on `HubController` for each checkbox above. The test does not open a sound card or a camera.
