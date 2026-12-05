# 03: Search in Personen

**What to build:** **Personen** has its own search text. Empty, it lists the **Person**s of the active **Context**. Typing narrows that list and appends **DirectoryPerson**s from Teams Org and Teams Personal **Account**s in that **Context**. A hit whose email belongs to a visible **Person** has no second row. That **Account** appears on her card as a chat and call path while the hit belongs to the current search, and the search alone does not record the **Account**. A hit whose email belongs to a **Person** the filter is hiding stays its own row and offers no «Hinzufügen». Chat or call on that row records the **Account**, and she then appears in this **Context**. A directory failure leaves the **Person** list in place and shows the error on the search. Providers without people search add no hits.

**Blocked by:** 02 — Chat and call paths on the person card.

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/ui_people.rs`

**Status:** ready-for-agent

- [ ] The **Hub** keeps a **Personen** search text separate from Chats and Calls. An empty text lists **Person**s of the active **Context** only.
- [ ] Typing narrows those **Person**s and appends **DirectoryPerson**s from Teams Org and Teams Personal **Account**s in that **Context**. A provider without people search adds none. A directory error leaves the **Person** list and surfaces the error.
- [ ] A hit whose email belongs to a visible **Person** is not a second row. Its **Account** is a path on her card only while the hit is in the current search. The search does not record that **Account**.
- [ ] A hit whose **Person** is hidden by the **Context** filter stays a row without «Hinzufügen». Chat or call records the **Account** on that **Person**, and she then appears in this **Context**.
- [ ] Headless test on `HubController`. The test uses a fake directory and does not open a browser.
