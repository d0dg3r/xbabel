# 01: Computer lists devices on Geräte

**What to build:** The Geräte page lists the computer's microphones, speakers, and cameras with no **Account** connected. The system default is first on each row. A monitor of an output is not a microphone. A virtual device the user routes sound through stays. Opening Geräte loads the list. «Geräte aktualisieren» / "Refresh devices" loads it again and leaves the saved **HubCallDevices**. An empty computer leaves each row on the system default and reads «Keine Geräte gefunden» / "No devices found". The hint that devices appear once a call-capable **Account** is connected is gone. A missing saved device keeps its name, shows «Nicht verbunden» / "Not connected", and keeps its key. Noise suppression, music mode, mirror, search for the three rows, and **HubBackup** stay as they are.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/hub_call_devices.rs`, `crates/xbabel-app/src/ui_settings.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] The **Hub** reports the computer stand-in's microphones, speakers, and cameras with no **Account** connected. The system default is the first option on each row.
- [ ] A monitor of an output is absent from the microphones. A virtual device the stand-in offers is present.
- [ ] `ui_settings.rs` calls the **Hub** to load the list when Geräte opens. `main.rs` installs the computer list at start. The headless test drives that install with the stand-in and does not open PipeWire.
- [ ] «Geräte aktualisieren» / "Refresh devices" replaces the list and leaves the saved keys.
- [ ] An empty stand-in leaves all three rows on the system default and reports «Keine Geräte gefunden» / "No devices found". The account hint is absent.
- [ ] Noise suppression, music mode, and mirror on Geräte stay as they are.
- [ ] A missing saved device keeps its name, shows «Nicht verbunden» / "Not connected", and keeps its key. The other roles stay.
- [ ] Search for «Mikrofon» while German is active opens Geräte and marks that row. "Microphone" does not hit while German is active.
- [ ] A **HubBackup** of a saved microphone restores that microphone and keeps the backup's **InterfaceLanguage**.
- [ ] Headless test on `HubController` for each checkbox above.
