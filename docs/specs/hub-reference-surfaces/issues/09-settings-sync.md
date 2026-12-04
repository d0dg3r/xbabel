# 09: Settings sync

**What to build:** **Settings** gains a flat page, «Sync». The interval is 5, 15, or 60 minutes, and it starts at 15. It schedules calendar and mail sync only. A Teams **Conversation** is not polled on that clock. The **Hub** time zone is an IANA name. Empty or unknown means the operating system's zone. Both apply immediately. A **HubBackup** carries them.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/config.rs`, `crates/xbabel-app/src/controller/settings_areas.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] The **Hub** reports 15 minutes when nothing is stored and when the stored value is not 5, 15, or 60. Setting 5 or 60 stores that interval. Choosing the interval that is already saved writes nothing.
- [ ] That interval is the wait for calendar sync and mail sync. A Teams **Conversation** refresh does not take this interval. Changing the interval leaves **HubTextSize** unchanged.
- [ ] An empty or unknown time zone resolves to the operating system's zone. A stored IANA name is reported back. A **HubBackup** restores the interval and the name. A backup that lacks them restores 15 minutes and the system zone.
- [ ] The page title is «Sync» in both **InterfaceLanguage**s. Search for «Sync» opens the page and marks the field.
- [ ] Headless test on `HubController` for each checkbox above.
