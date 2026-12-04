# 02: Last source drops a source-only Account

**What to build:** When an **Account** exists only as sources and the user commits removal of its last **CalendarSource**, **MailSource**, or **AddressBookSource**, the list row disappears and that **Account**'s secrets go with it. The armed question says that the **Account** leaves the list and its secrets go, in addition to the local stock of the source. When other sources of that **Account** remain, or the **Account** has its own configuration row, the question does not claim that the **Account** leaves.

**Blocked by:** 01: Remove one source, the Account stays

**Touches:** `crates/xbabel-app/src/controller/settings_accounts.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] The **Hub** question for the last source of a source-only **Account** names that **Account** leaving the list and its secrets going, as well as the local stock of the source.
- [ ] Commit of that last source removes the list row and the **Account** secrets.
- [ ] The question for a source that is not the last, and for a source of a configuration **Account**, does not say that the **Account** leaves. That **Account** row stays.
- [ ] Headless test on `HubController` for each checkbox above.
