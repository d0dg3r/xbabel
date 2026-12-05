# 10: Google People writes one entry

**What to build:** Google People creates, replaces, and deletes one entry for one **AddressBookSource**. The entry is the display name, the emails, and the phones. Nothing else on the person resource is sent.

**Blocked by:** 07 — Write one AddressBookSource.

**Touches:** `crates/xbabel-mail/src/google.rs`

**Status:** ready-for-agent

- [ ] The Google People **AddressBookProvider** creates, replaces, and deletes one entry of name, emails, and phones for one **AddressBookSource** against an HTTP double.
- [ ] A replace sends that entry only. A delete removes that entry only. The double records no street, photo, birthday, note, or distribution list.
- [ ] Headless test on the Google People provider. The test does not open a browser or write a token to disk.
