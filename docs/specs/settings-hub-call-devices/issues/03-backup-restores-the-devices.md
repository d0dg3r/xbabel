# 03: Backup restores the devices

**What to build:** A **HubBackup** of a **Hub** with saved **HubCallDevices** restores that microphone, speaker, and camera on import. The **InterfaceLanguage** in that backup stays whatever the backup stored. A backup that has no **HubCallDevices** restores the system default for all three. Import uses the same resolve rule as a normal launch. Sealing and the passphrase stay as they are.

**Blocked by:** 01: Call devices card

**Touches:** `crates/xbabel-app/src/controller/hub_backup.rs`

**Status:** ready-for-agent

- [ ] The **Hub** imports a **HubBackup** taken with a saved microphone, speaker, and camera back to those three devices. The **InterfaceLanguage** from that backup stays in place.
- [ ] The **Hub** imports a **HubBackup** that has no **HubCallDevices** as the system default for all three roles.
- [ ] Headless test on `HubController` for each checkbox above.
