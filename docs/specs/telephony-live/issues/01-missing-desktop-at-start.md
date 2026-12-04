# 01: Missing desktop at start

**What to build:** When the **Hub** starts without a tray service, it reports one sentence in the active **InterfaceLanguage** and can still place a **Call**. When no shortcut surface is bound, it reports the sentence it already uses for that gap. One shortcut the compositor rejects stays unbound, and the other two stay bound. Switching **InterfaceLanguage** switches the sentence and leaves the bindings in place.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/controller/interface_language.rs`

**Status:** ready-for-agent

- [ ] The **Hub** reports one tray-missing sentence while German is active, and the English sentence while English is active. Switching **InterfaceLanguage** switches that sentence and leaves any shortcut bindings in place.
- [ ] With the tray service missing, the **Hub** still places a **Call**. The shortcut-missing sentence stays the existing «Keine Hotkey-Oberfläche gebunden» / "No hotkey surface is bound".
- [ ] One rejected shortcut leaves the other two bound. The defaults stay the media mute key, `Super+Shift+A`, and `Super+Shift+H`, and `Ctrl+K` stays unbound.
- [ ] Headless test on `HubController` for each checkbox above.
