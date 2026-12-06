# 04: Address-book writes use the Person

**What to build:** Creating, replacing, adding, removing, and reconciling an **AddressBookSource** uses the **Person** the Hub already has. The user does not type her name, emails, and phones a second time. A switched-off source refuses the write. A source that fails is named, the local **Person** stays, and sources that already succeeded stay written. Mail on the card stays read-only.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/address_book.rs`, `crates/xbabel-app/src/controller/people.rs`, `crates/xbabel-app/src/ui_people.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** done

- [x] The **Hub** address-book module reads the **Person** for create, replace, add, remove, and reconcile. `ui_people.rs` does not copy her name, emails, and phones back into the write.
- [x] A switched-off **AddressBookSource** is refused. A failed source is named, the local **Person** stays, and successful writes stay. Mail on the card stays read-only.
- [x] The merge index is not a public **Hub** interface. Core person-mail tests still cover the merge.
- [x] Headless test on the address-book module with a fake address-book provider. The test does not open a browser or write a token to disk.
