# 04: Default CalendarSource of a Context

**What to build:** The **Account** card and the existing **Context** choice set the same default **CalendarSource**, immediately, with no question. Only a switched-on, writable **CalendarSource** of that **Context** can be the default. The **Work** choice offers only those of **Work**. The **Personal** choice offers only those of **Personal**. The row that is already the default shows the badge and no set-default action. Switching the current default off clears the default of that **Context** and promotes nothing. Removing the current default clears it and promotes nothing. The armed removal question says that the default will go, and names no successor, only when that source is the default. Setting the default does not disarm an armed source question.

**Blocked by:** 01: Remove one source, the Account stays

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-app/src/controller/settings_accounts.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] The **Hub** sets the same default **CalendarSource** for a **Context** from the **Account** card and from the **Context** choice. A switched-off source, a read-only source, and a source of the other **Context** cannot become it.
- [ ] The current default shows the badge and no set-default action. Switching it off clears that **Context**'s default and selects no other source.
- [ ] Removing the current default clears it and selects no other source. The armed question mentions that the default goes, and names no successor, only when the source is the default. Setting the default leaves an armed source question armed.
- [ ] Headless test on `HubController` for each checkbox above.
