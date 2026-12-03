# 04: Disconnect an Account after a question

**What to build:** «Konto löschen» on the **Settings** **Account** detail card arms a question and deletes nothing. The question names the **Hub** label and says that sources, keyring secrets, and the local history of this **Account** will go away. The delete action is replaced on the card by «Trennen» / "Disconnect" and «Abbrechen» / "Cancel", with no system dialog. Cancel leaves the **Account**, its secrets, its sources, and its history as they were. Disconnect removes a configuration **Account** and a source-only **Account**, including calendar, mail, address book, SIP, Matrix, Slack, Talk, and plugin rows, their keyring secrets, and local **Conversation**, **Channel**, and **DraftProposal** history. A running Teams **Session** for that **Account** stops. A default calendar that pointed at a removed source is cleared.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-app/src/controller/settings_accounts.rs`, `crates/xbabel-app/src/ui_settings.rs`, `crates/xbabel-store/src/sqlite.rs`

**Status:** ready-for-agent

- [ ] The **Hub** arms removal without deleting the **Account**, its secrets, its sources, or its history.
- [ ] Cancel clears the question and leaves that state unchanged.
- [ ] Disconnect removes a configuration **Account** and a source-only **Account**, including mail, address book, SIP, chat, and plugin rows, their keyring secrets, and local history.
- [ ] A Teams **Session** for that **Account** is stopped, and a default calendar that pointed at a removed source is cleared.
- [ ] Headless test on `HubController` for each checkbox above.
