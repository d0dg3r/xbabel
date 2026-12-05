# 11: CardDAV writes one entry

**What to build:** CardDAV creates, replaces, and deletes one entry for one **AddressBookSource**. The entry is the display name, the emails, and the phones. Nothing else in the vCard is sent.

**Blocked by:** 07 — Write one AddressBookSource.

**Touches:** `crates/xbabel-mail/src/carddav.rs`

**Status:** ready-for-agent

- [ ] The CardDAV **AddressBookProvider** creates, replaces, and deletes one entry of name, emails, and phones for one **AddressBookSource** against an HTTP double.
- [ ] A replace sends that entry only. A delete removes that entry only. The double records no street, photo, birthday, note, or distribution list.
- [ ] Headless test on the CardDAV provider. The test does not open a browser or write a password to disk.
