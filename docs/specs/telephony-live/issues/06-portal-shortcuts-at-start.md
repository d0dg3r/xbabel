# 06: Portal shortcuts at start

**What to build:** The Linux **Hub** start binds the stored Mute, Answer, and Hangup chords through the XDG desktop portal GlobalShortcuts. The first bind may ask the compositor once. With no portal, the **Hub** reports the shortcut-missing sentence from ticket 01 and still places a **Call**. `Ctrl+K` stays unbound. The test does not open a real portal.

**Blocked by:** 01: Missing desktop at start

**Touches:** `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/linux_hotkeys.rs`

**Status:** ready-for-agent

- [ ] The Linux **Hub** start binds the stored Mute, Answer, and Hangup chords through the desktop portal. `Ctrl+K` stays unbound.
- [ ] With no portal, the **Hub** reports the shortcut-missing sentence from ticket 01 and still places a **Call**. The recording shortcut double remains the double for dispatch tests.
- [ ] Headless test on `HubController` for the missing-portal sentence. The test does not open a portal.
