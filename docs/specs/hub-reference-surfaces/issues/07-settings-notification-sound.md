# 07: Settings notification sound

**What to build:** **Settings** gains a flat page, «Benachrichtigungen» / "Notifications", with one **Hub**-wide sound switch. It starts on. Off means no sound for an incoming **Call** and no sound for a new unread **Conversation**. Quiet hours stay on the Hub card and still gate sounds while the switch is on. The switch applies immediately. A **HubBackup** carries it. A missing value is on.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/config.rs`, `crates/xbabel-app/src/controller/settings_areas.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] The **Hub** reports the sound switch on when nothing is stored, and on when the stored value is unknown. Turning it off stores off. Turning it on again stores on. Choosing the value that is already saved writes nothing.
- [ ] While the switch is off, an incoming **Call** and a new unread **Conversation** produce no sound. While it is on, quiet hours for the active **Context** still gate those sounds. Changing the switch leaves the quiet-hours flags unchanged, and changing quiet hours leaves the switch.
- [ ] A **HubBackup** restores the switch. A backup that lacks it restores on.
- [ ] The page title is «Benachrichtigungen» in German and "Notifications" in English. Search for the active title opens the page and marks the switch.
- [ ] Headless test on `HubController` for each checkbox above.
