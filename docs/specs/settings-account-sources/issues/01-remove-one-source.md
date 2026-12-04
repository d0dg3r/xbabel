# 01: Remove one source, the Account stays

**What to build:** On the **Account** card, removing a **CalendarSource**, **MailSource**, or **AddressBookSource** arms a question and deletes nothing. The question names the source and says that the local stock of this source will go. «Trennen» / "Disconnect" and «Abbrechen» / "Cancel" replace only the remove action. Cancel leaves the source, its secret, its local stock, and the **Account** as they were. Commit removes that source even when it is switched off or, for a calendar, read-only. Sibling sources stay. A configuration **Account** stays, and a running Teams **Session** for it stays up. A **UnifiedEvent** that came only from the removed **CalendarSource** disappears. A **UnifiedEvent** that also belongs to another **CalendarSource** stays, without the removed source. **MailMessage**s of a removed **MailSource** disappear. A **Person** who remains through another source stays. A **Person** who existed only through the removed source leaves. A secret that belongs only to the source goes with it. A secret that belongs to the **Account** stays. The on/off switch and the color dot stay usable and do not disarm the question. On the mixed calendar list the same question removes the **CalendarSource**. Mail and address-book questions are offered on the **Account** card.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-app/src/controller/settings_accounts.rs`, `crates/xbabel-app/src/ui_settings.rs`, `crates/xbabel-store/src/sqlite.rs`

**Status:** ready-for-agent

- [ ] The **Hub** arms removal of one **CalendarSource**, **MailSource**, or **AddressBookSource** and deletes nothing. A switched-off source and a read-only **CalendarSource** can be armed.
- [ ] Cancel clears the question and leaves the source, its secret, its local stock, and the **Account** unchanged.
- [ ] Commit removes that source. Sibling sources stay. The configuration **Account** stays, and its Teams **Session** is still wanted. The **Account** secret stays. A source-only secret for the removed source is gone.
- [ ] A **UnifiedEvent** that used only the removed **CalendarSource** is gone. A merged **UnifiedEvent** stays without that source. **MailMessage**s of a removed **MailSource** are gone. A **Person** who still has another source stays. A **Person** who does not leaves.
- [ ] The armed question names the source and the loss of its local stock. The switch and the color dot do not disarm it. A mixed-list calendar row arms this source removal. Mail and address-book removal are offered on the **Account** card.
- [ ] Headless test on `HubController` for each checkbox above.
