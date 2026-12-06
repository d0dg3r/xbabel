# 08: The Hub stops counting pages

**What to build:** Chats and Groups say «Ältere Chats werden geladen…» while a Teams Org list is still walking older pages. Channels show neither that line nor «Weitere laden…». The first Org sync shows the newest page, then older pages one at a time, past the old five-page cap. A later refresh updates the newest page and keeps the older chats already walked. Teams Personal stays one snapshot. «Weitere laden…» remains for a provider that has older pages and does not walk them, capped at five pages. The user never chooses a page number. The one-second refresh still updates the list.

**Blocked by:** 07 — ChatProvider answers for the whole list.

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** ready-for-agent

- [ ] The **Hub** asks **ChatProvider** for the conversation list, the open stream, and load-more. It does not pass a page number.
- [ ] `ui_calendar.rs` shows «Ältere Chats werden geladen…» on Chats and Groups while an Org walk is in progress, and shows «Weitere laden…» for a provider that does not walk, capped at five pages. Channels show neither line.
- [ ] `main.rs` refreshes on the one-second tick by asking for the list. It does not advance a page number. Teams Personal stays one snapshot. A later refresh keeps older chats already walked.
- [ ] The Teams Org **ChatProvider** still walks `backwardLink` inside the adapter. A one-shot adapter does not gain an archive.
- [ ] Headless test on `HubController` for the two lines and the tick, and on the Teams Org **ChatProvider** for the walk. The `ui_calendar.rs` and `main.rs` checkboxes stay open until those files call the **Hub**. No browser.
