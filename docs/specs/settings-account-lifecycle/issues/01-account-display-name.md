# 01: Account display name

**What to build:** On the **Settings** **Account** detail card, the name the **Hub** shows can be changed. Enter or leaving the field stores it. An empty or whitespace-only name is refused and the previous name stays. The **Provider** identity line does not change. On a configuration row, **CalendarSource**, **MailSource**, and **AddressBookSource** names stay. On a source-only row, the name the list already shows changes, and sibling sources of that **Account** keep their own names.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/settings_accounts.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] The **Hub** list and detail card show the new **Account** label after Enter or leaving the field.
- [ ] The **Provider** identity line is unchanged.
- [ ] A configuration row leaves **CalendarSource**, **MailSource**, and **AddressBookSource** names unchanged.
- [ ] A source-only row changes the listed name and leaves sibling source names unchanged.
- [ ] An empty or whitespace-only name leaves the previous label in place.
- [ ] Headless test on `HubController` for each checkbox above.
