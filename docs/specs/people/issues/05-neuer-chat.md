# 05: Neuer Chat

**What to build:** The conversation list no longer shows a permanent people search. «Neuer Chat» / "New chat" replaces that list with a search of **Person**s and **DirectoryPerson**s in the active **Context**, using its own text, and starts a 1:1 only. One chat path opens from a row click and ends the search. Several chat paths ignore a row click and open from the chosen button. Cancel restores the conversation list and writes nothing. This mode does not open the person card, place a **Call**, offer «Hinzufügen», or create a **Person**. The Calls search stays in place.

**Blocked by:** 03 — Search in Personen.

**Touches:** `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/controller/chats.rs`

**Status:** ready-for-agent

- [ ] The **Hub** conversation list has no permanent people search. The Calls search is still there.
- [ ] «Neuer Chat» replaces the list and searches **Person**s and **DirectoryPerson**s in the active **Context** with its own text. It does not offer «Hinzufügen», a **Call**, or the person card, and it does not create a **Person**.
- [ ] One chat path opens that 1:1 from the row and ends the search, focusing an existing **Conversation** on that **Account**. Several paths do nothing on a row click and open from the button. Cancel restores the list and writes nothing.
- [ ] Headless test on `HubController`. The test does not open a browser.
