# 07: Write one AddressBookSource

**What to build:** «Neu» / "New" takes a name, at least one email, optional phones, and exactly one switched-on **AddressBookSource**. The write creates that entry and the local **Person** in the source's **Context**. No email, or cancel, writes nothing. An existing **Person** can be added to one source that does not have her, changed on that source, or removed from that source. The card shows that source's own name, emails, and phones. Other sources stay unchanged. A switched-off source is not a target. The **Person** remains while another source, remaining mail, or a local save still identifies her. She leaves the list when the removed entry was her last anchor. A local **DirectoryPerson** save still does not write a source by itself.

**Blocked by:** 04 — Local save of a DirectoryPerson.

**Touches:** `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-app/src/controller/people.rs`, `crates/xbabel-app/src/ui_people.rs`

**Status:** ready-for-agent

- [ ] The **Hub** «Neu» writes one switched-on **AddressBookSource** and creates the **Person** in that source's **Context**. The recorded write is that source plus the name, emails, and phones. Missing email or cancel records no write. Other sources stay unchanged.
- [ ] The **Hub** can add, replace, or remove one source's entry for an existing **Person**. The card shows that source's own fields. A switched-off source cannot be written. Editing one source does not write the others.
- [ ] The **Person** stays while another **AddressBookSource**, remaining mail, or a local save still identifies her, and leaves the list when the last anchor is removed. Saving a **DirectoryPerson** still records no **AddressBookSource** write.
- [ ] Headless test on `HubController` with a fake address-book provider that records each write. The test does not open a browser or put a token on disk.
