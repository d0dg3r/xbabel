# 06: Settings Geräte

**What to build:** **Settings** gains a flat page, «Geräte» / "Devices", beside the **Account** studio. The page holds the existing **HubCallDevices** (microphone, speaker, camera) and, beside them, noise suppression, music mode, and mirror-self-view. Choices apply immediately and grow no save button. A **Call** starts from the saved values. A change during that **Call** lasts for the **Call** and does not write the saved values back. A missing or unknown device is the system device. Noise suppression starts at Auto, music mode starts off, and mirror starts on. The device list follows the rules **HubCallDevices** already has, including «Nicht verbunden» for a missing saved device. A **HubBackup** carries the page. **HubTextSize** and the **Account** studio stay. The Hub card no longer holds «Anrufgeräte».

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/config.rs`, `crates/xbabel-app/src/controller/settings_areas.rs`, `crates/xbabel-app/src/ui_settings.rs`, `crates/xbabel-app/src/controller/chats.rs`

**Status:** ready-for-agent

- [ ] The **Hub** reports a Geräte area whose page is flat, not master-detail. It exposes **HubCallDevices** plus noise suppression, music mode, and mirror. The Hub area no longer exposes the «Anrufgeräte» card. **HubTextSize** on the Hub card stays.
- [ ] A missing or unknown device choice resolves to the system device, and the other roles stay. Noise suppression defaults to Auto, music mode to off, and mirror to on. Choosing the value that is already saved writes nothing.
- [ ] When a **Call** becomes active, the **Hub** applies the saved microphone, speaker, camera, noise suppression, music mode, and mirror once. A later change on that **Call** leaves the saved values unchanged.
- [ ] A **HubBackup** of a configured page restores those values. A backup that lacks them restores the defaults above. The **Account** studio is unchanged by the restore.
- [ ] The labels are «Geräte», «Mikrofon», «Lautsprecher», «Kamera», «Rauschunterdrückung», «Music Mode», and «Spiegel» in German, and "Devices", "Microphone", "Speaker", "Camera", "Noise suppression", "Music mode", and "Mirror" in English. Search for the active language's page title opens Geräte and marks the field. The other language's title does not have to hit.
- [ ] The **surface** seam reports this page as the flat settings page, not a master-detail.
- [ ] Headless test on `HubController` for the values, the one-time apply, the backup, and the search. Headless test on the **surface** seam for the flat page.
