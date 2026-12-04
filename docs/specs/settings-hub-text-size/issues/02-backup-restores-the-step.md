# 02: Backup restores the step

**What to build:** A **HubBackup** of a **Hub** set to «Grösser» restores «Grösser» on import, with title, body, and meta at 22, 16, and 14. A backup that has no **HubTextSize** restores «Standard», with 20, 14, and 12. Import uses the same resolve rule as a normal launch. The **InterfaceLanguage** in that backup stays whatever the backup stored. Sealing and the passphrase stay as they are.

**Blocked by:** 01: Standard and Larger

**Touches:** `crates/xbabel-app/src/controller/hub_backup.rs`

**Status:** ready-for-agent

- [ ] The **Hub** imports a **HubBackup** taken at «Grösser» back to «Grösser» and the sizes 22, 16, and 14. The **InterfaceLanguage** from that backup stays in place.
- [ ] The **Hub** imports a **HubBackup** that has no **HubTextSize** as «Standard» and the sizes 20, 14, and 12.
- [ ] Headless test on `HubController` for each checkbox above.
