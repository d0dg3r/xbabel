# 08: Settings startup

**What to build:** **Settings** gains a flat page, «Start» / "Startup". Opening the **Hub** at login starts off. The section that opens at launch starts at **Today** and can be only one of the six rail sections. Both choices apply immediately. A **HubBackup** carries them. A missing or unknown launch section is **Today**.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/config.rs`, `crates/xbabel-app/src/controller/settings_areas.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] The **Hub** reports start-at-login off when nothing is stored. Turning it on stores on. Turning it off stores off. Choosing the value that is already saved writes nothing.
- [ ] The launch section is **Today** when nothing is stored and when the stored value is not one of the six rail sections. Setting Chats, Calendar, **Calls**, Drafts, or **Settings** stores that section. The six rail sections themselves do not change.
- [ ] The next launch opens the saved section. Start-at-login off does not launch the **Hub** at login.
- [ ] A **HubBackup** restores both choices. A backup that lacks them restores off and **Today**.
- [ ] The page title is «Start» in German and "Startup" in English. Search for the active title opens the page and marks the field.
- [ ] Headless test on `HubController` for each checkbox above.
