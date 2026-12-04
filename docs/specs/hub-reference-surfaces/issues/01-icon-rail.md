# 01: Icon rail

**What to build:** The rail shows one icon each for **Today**, Calendar, Chats, **Calls**, Drafts, and **Settings**. The section name appears only as a hint on hover, in the active **InterfaceLanguage**. The active icon uses the quiet gold tint. An inactive icon has no card behind it. The Chats icon keeps its unread count when that count is greater than zero. The title bar keeps the logo, the name xbabel, the command palette, and the **Context** filter (**All**, **Work**, **Personal**). The name stays readable and is not clipped to the rail width.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/surface.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** ready-for-agent

- [ ] The **Hub** reports exactly those six rail sections, in that order, with no added section. Each entry exposes an icon identity and a hover name, and the row itself is not a text label. The Chats unread count is present only when it is greater than zero.
- [ ] The hover name follows the active **InterfaceLanguage**. Switching language changes the hint and leaves the six sections in place.
- [ ] The **surface** seam reports an icon-rail width token narrower than the labeled rail it replaces, a quiet gold tint for the active icon that is not the filled gold role, and no card surface for an inactive icon. The title bar's leading cluster is not forced to that rail width token.
- [ ] The **Context** filter stays **All**, **Work**, and **Personal** on the title bar.
- [ ] Headless test on `HubController` for the rail entries, the unread count, and the hover name. Headless test on the **surface** seam for the rail token, the tint, and the title-bar width.
