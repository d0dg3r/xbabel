# 06: Actions on an open Conversation or Channel

**What to build:** J and K move the list of the active icon, including **Channel** rows, and do nothing while a text input is focused or the list is empty. `Ctrl+.`, send, refresh, summarise, translate, and the person card follow an open **Conversation** or **Channel** on Chats, Groups, and Channels. Anrufen and Video stay on a Direct only. «Ältere Chats werden geladen…» shows on Chats and Groups while older Org pages are still arriving, and does not show on Channels. The compact bar of a dialing or connected **Call** shows on Groups and Channels, as it already does on Chats.

**Blocked by:** 02 — Channels icon

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/ui_calendar.rs`

**Status:** done

- [x] The **Hub** moves the active icon's list with J and K, including **Channel** rows, and ignores those keys while a text input is focused or the list is empty.
- [x] `Ctrl+.`, send, refresh, summarise, translate, and the person card are available on Chats, Groups, and Channels while a **Conversation** or **Channel** is open.
- [x] Anrufen and Video are offered on a Direct and are absent on a Group, a **MeetingChat**, and a **Channel**.
- [x] «Ältere Chats werden geladen…» shows on Chats and Groups while older Org pages are arriving, and is absent on Channels.
- [x] The compact bar of a dialing or connected **Call** shows on Groups and on Channels.
- [x] Headless test on `HubController`. No window.
