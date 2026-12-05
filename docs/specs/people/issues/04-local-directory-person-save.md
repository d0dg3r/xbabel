# 04: Local save of a DirectoryPerson

**What to build:** «Hinzufügen» on a **DirectoryPerson** who has an email and is not yet a **Person** stores her name, email, the **Context** of her **Account**, and that **Account** on a local **Person**. The hit stays a **DirectoryPerson**. No **AddressBookSource** is written. The same email does not create a second **Person**. Without an email there is no save. Chat or call on someone who is not a **Person** opens the 1:1 or places the **Call** and does not create her. The mail list appears once she is a **Person**. She remains after a restart, and she remains when the last **AddressBookSource** entry for her email is removed.

**Blocked by:** 03 — Search in Personen.

**Touches:** `crates/xbabel-app/src/controller/people.rs`, `crates/xbabel-core/src/person_mail.rs`, `crates/xbabel-store/src/sqlite.rs`

**Status:** ready-for-agent

- [ ] The **Hub** saves a **DirectoryPerson** with an email who is not yet a **Person**: name, email, **Context**, and **Account**. The hit stays a **DirectoryPerson**. No **AddressBookSource** write is recorded.
- [ ] The **Hub** does not save when the email is missing or already belongs to a **Person**. Chat or call on someone who is not a **Person** does not create one. **MailMessage**s appear on the card only after she is a **Person**.
- [ ] The saved **Person** and her kept **Account** are still there after a restart. Removing the last **AddressBookSource** entry for her email leaves her in the list.
- [ ] Headless test on `HubController`, including a store round-trip. The test does not open a browser or write a token to disk.
