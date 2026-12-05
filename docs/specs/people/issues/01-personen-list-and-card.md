# 01: Personen list and person card

**What to build:** **Personen** is a **Hub** section directly after Chats. Its shortcut is 4. Calls, Drafts, and **Settings** become 5, 6, and 7. The German hover name is «Personen» and the English name is "People", following **InterfaceLanguage**. The list shows the cached **Person**s of the active **Context**, sorted by display name and then by email. A row shows the name and every email, or the phone numbers when there is no email. An empty **Context** shows an empty list. Opening the section does not pull Graph, Google, or CardDAV. Choosing a row stays in **Personen** and shows that **Person**'s existing mail card. The command palette still searches **UnifiedEvent**s only.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/ui_people.rs`, `crates/xbabel-app/src/controller/people.rs`

**Status:** ready-for-agent

- [ ] The **Hub** rail offers **Personen** after Chats, with shortcut 4, and Calls, Drafts, and **Settings** on 5, 6, and 7. The hover name follows **InterfaceLanguage**.
- [ ] The **Hub** lists cached **Person**s of the active **Context**, sorted by display name then email. A row shows every email, or the phones when there is no email. Another **Context**'s **Person** stays off the list.
- [ ] Opening **Personen** does not sync **AddressBookSource**s. Choosing a row stays in **Personen** and shows that **Person**'s **MailMessage** card.
- [ ] An empty **Context** shows an empty list. The command palette still searches **UnifiedEvent**s only.
- [ ] Headless test on `HubController`. The test does not open a browser or a live directory.
