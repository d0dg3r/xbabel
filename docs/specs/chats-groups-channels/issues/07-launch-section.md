# 07: Launch section

**What to build:** The **Hub** opens on the icon that was active last, including Groups, Channels, and **Personen**. Settings lists the launch choices with the rail hover names, so Groups, Channels, and **Personen** appear as «Gruppen» / «Groups», «Kanäle» / «Channels», and «Personen» / «People». A stored value the **Hub** does not know still opens Today. Today, Calendar, Chats, **Calls**, Drafts, **Settings**, and **Personen** still resolve to their own icons.

**Blocked by:** 02 — Channels icon

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/startup.rs`, `crates/xbabel-app/src/controller/settings_areas.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] The **Hub** starts on the last active icon, including Groups, Channels, and **Personen**.
- [ ] The Settings launch choices are the rail hover names for all nine icons, in the active **InterfaceLanguage**.
- [ ] A stored launch value the **Hub** does not know opens Today. Today, Calendar, Chats, **Personen**, **Calls**, Drafts, and **Settings** still open those icons.
- [ ] Headless test on `HubController`. No window.
