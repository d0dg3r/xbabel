# 09: Graph writes one entry

**What to build:** Microsoft Graph creates, replaces, and deletes one contacts entry for one **AddressBookSource**. The entry is the display name, the emails, and the phones. Nothing else on the contact is sent.

**Blocked by:** 07 — Write one AddressBookSource.

**Touches:** `crates/xbabel-mail/src/graph.rs`

**Status:** ready-for-agent

- [ ] The Graph **AddressBookProvider** creates, replaces, and deletes one entry of name, emails, and phones for one **AddressBookSource** against an HTTP double.
- [ ] A replace sends that entry only. A delete removes that entry only. The double records no street, photo, birthday, note, or distribution list.
- [ ] Headless test on the Graph provider. The test does not open a browser or write a token to disk.
