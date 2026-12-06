# 06: Three people searches

**What to build:** **Personen** keeps its own search text. **Neuer Chat** keeps its own. Chats, Calls, and the cockpit share one text, and moving among those three keeps it. Changing that text searches once. Focus does not run a second search. The shared field shows chat, audio, video, and SIP paths, and no «Hinzufügen». A row click runs only when the row has one path. **Personen** still offers «Hinzufügen» when the email is not already a **Person**, and a directory failure there leaves the **Person** list and shows the error. **Neuer Chat** stays chat-only. A **DirectoryPerson** whose email matches a visible **Person** is one row. Each search follows the active **Context**. The people field stays on Chats and on Calls.

**Blocked by:** 05 — Local save and kept Accounts.

**Touches:** `crates/xbabel-app/src/controller/people.rs`, `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/ui_people.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** ready-for-agent

- [ ] The **Hub** search module owns the three texts. **Personen** and **Neuer Chat** stay independent. Chats, Calls, and the cockpit share one text. One text change runs one search. Focus does not run another.
- [ ] `ui_calendar.rs` paints the shared field on Chats and on Calls, and in the cockpit, from that one text. A row click runs only for a single path. The field has no «Hinzufügen». Chat, audio, video, and SIP paths stay.
- [ ] `ui_people.rs` still offers «Hinzufügen» when the email is not already a **Person**. A directory failure leaves the **Person** list and shows the error. **Neuer Chat** stays chat-only: no **Call**, no SIP path, no «Hinzufügen».
- [ ] `main.rs` writes the shared field with one search. A hit whose email matches a visible **Person** is one row. The active **Context** still filters each search.
- [ ] Headless test on the search module for the three texts, the row actions, and the single search. The shell checkboxes stay open until `ui_calendar.rs`, `ui_people.rs`, and `main.rs` call that module.
