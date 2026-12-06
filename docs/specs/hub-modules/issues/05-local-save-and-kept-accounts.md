# 05: Local save and kept Accounts

**What to build:** Saving a **DirectoryPerson** stays on the Hub. It does not create an **AddressBookSource** entry. Search, opening a **Conversation**, and placing a **Call** leave every source as it is. An **Account** is kept when a **DirectoryPerson** is saved onto a **Person**, or when chat or a **Call** uses that **Account** for a **Person** who already exists. Search alone does not keep an **Account**.

**Blocked by:** 04 — Address-book writes use the Person.

**Touches:** `crates/xbabel-app/src/controller/people.rs`, `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** ready-for-agent

- [ ] The **Hub** local save of a **DirectoryPerson** does not write an **AddressBookSource**. Search, opening a **Conversation**, and placing a **Call** do not write one either.
- [ ] Chat or a **Call** reports a used **Account** to the address-book module when the **Person** already exists. The callers do not hold the kept-**Account** map. Search does not report one.
- [ ] Headless test on the address-book module for the save and the kept **Account**, and on `HubController` for the chat and **Call** report. No browser. No token on disk.
