# 05: Account label under the calendar name

**What to build:** Wherever **CalendarSource**s of more than one **Account** are listed together, the **Hub** name of the **Account** sits under the calendar name. That includes the mixed calendar list and the default **Context** choice. The open **Account** card does not repeat that name on its own sources. Two same-named **CalendarSource**s of one **Account** keep their own color dots and gain no second name.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/settings_accounts.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] The **Hub** row for a **CalendarSource** on the mixed list and on the default **Context** choice includes the **Hub** label of its **Account** under the calendar name.
- [ ] The open **Account** card's own sources do not repeat that **Account** label. Same-named sources of one **Account** keep distinct color dots and no invented name.
- [ ] Headless test on `HubController` for each checkbox above.
