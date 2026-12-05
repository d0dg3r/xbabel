# 08: Reconcile selected AddressBookSources

**What to build:** When the user asks, the **Hub** copies the **Person**'s current name, emails, and phones onto each switched-on **AddressBookSource** they selected. Sources they did not select stay as they are. Nothing reconciles in the background. A source that fails is named in the error. The local **Person** stays. Writes that already succeeded stay written.

**Blocked by:** 07 — Write one AddressBookSource.

**Touches:** `crates/xbabel-app/src/controller/people.rs`, `crates/xbabel-app/src/ui_people.rs`

**Status:** ready-for-agent

- [ ] The **Hub** writes the merged **Person**'s name, emails, and phones only to the switched-on **AddressBookSource**s the user selected. An unselected source, including a switched-off one, is not written.
- [ ] No reconcile runs because a search, a chat, a **Call**, or a timer happened.
- [ ] When one selected source fails, the **Hub** names that source, leaves the local **Person** in place, and keeps the sources that already succeeded.
- [ ] Headless test on `HubController` with a fake address-book provider. The test does not open a browser.
