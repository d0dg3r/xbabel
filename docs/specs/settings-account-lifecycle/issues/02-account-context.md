# 02: Account Context

**What to build:** The **Settings** **Account** detail card switches **Context** between **Work** and **Personal** immediately, with no save button. The **Account** and every **CalendarSource**, **MailSource**, **AddressBookSource**, SIP, Matrix, Slack, Talk, and plugin row for that id move together. Stored **Conversation**s, **Channel**s, and **DraftProposal**s for that **Account** show under the new **Context** without a new sync. A running Teams **Session** stays up on its existing profile. A **CalendarSource** that was the default for the **Context** it left is no longer that default. The destination **Context** keeps its current default.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/settings_accounts.rs`, `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-app/src/ui_settings.rs`, `crates/xbabel-store/src/sqlite.rs`

**Status:** ready-for-agent

- [ ] The **Hub** applies a **Context** switch on the **Account** detail card immediately.
- [ ] Every backing row for that **Account** id, including chat, SIP, and plugin rows, shows the new **Context**.
- [ ] Stored **Conversation**s, **Channel**s, and **DraftProposal**s for that **Account** match the new **Context** without a sync.
- [ ] A running Teams **Session** for that **Account** is still wanted after the switch.
- [ ] The departed **Context** loses a default **CalendarSource** that moved, and the destination **Context** keeps its default.
- [ ] Headless test on `HubController` for each checkbox above.
