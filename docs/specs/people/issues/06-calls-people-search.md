# 06: Calls search over Personen

**What to build:** The idle Calls side panel and the in-call cockpit keep a people search, with its own text, over **Person**s and **DirectoryPerson**s in the active **Context**. A hit offers chat and call, not the person card and not «Hinzufügen». A hit with more than one path, such as chat plus audio plus video, does nothing on a row click. The buttons choose. SIP stays audio. A Teams **Account** that can do video offers video.

**Blocked by:** 03 — Search in Personen.

**Touches:** `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/ui_call_cockpit.rs`, `crates/xbabel-app/src/controller/chats.rs`

**Status:** ready-for-agent

- [ ] The **Hub** idle Calls panel and the in-call cockpit search **Person**s and **DirectoryPerson**s in the active **Context**, with a text that is not the **Personen** text and not the **Neuer Chat** text.
- [ ] A hit offers chat and call. It does not open the person card and does not offer «Hinzufügen». SIP is audio. A Teams **Account** that can do video offers video.
- [ ] A hit with chat plus audio plus video does nothing on a row click. Each path runs from its button. One path still runs from the row.
- [ ] Headless test on `HubController`. The test does not open a browser or place a live **Call**.
