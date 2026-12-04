# 10: Call history

**What to build:** With no **Call** up, **Calls** shows a history. Each row has direction, counterpart, time, duration, and the **Account** badge. The filters are All, Missed, Incoming, and Outgoing. Missed means an incoming **Call** that ended without being answered. A failed outgoing **Call** stays under Outgoing. The active **Context** hides rows from other **Context**s. The **Hub** keeps the latest 100 rows per **Account**. History stays out of a **HubBackup**. A live **Call** still uses the cockpit, and only one **Call** runs at a time.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/config.rs`, `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/ui_call_cockpit.rs`

**Status:** ready-for-agent

- [ ] The **Hub**, while no **Call** is up, lists past **Call**s with direction, counterpart, time, duration, and **Account** badge. While a **Call** is up, the cockpit stays and this list is not the front surface.
- [ ] All shows every row in the active **Context**. Missed shows only an incoming **Call** that ended without being answered. Incoming and Outgoing show those directions. A failed outgoing **Call** is Outgoing and is not Missed.
- [ ] A row whose **Account** is outside the active **Context** is hidden. Switching **Context** does not delete it.
- [ ] The 101st row for one **Account** drops the oldest row for that **Account**. Another **Account** keeps its own 100.
- [ ] A **HubBackup** of a **Hub** that has history restores configuration and does not restore the history rows. Placing a second **Call** while one is up still follows the existing single-**Call** rule.
- [ ] The filter labels are «Alle», «Verpasst», «Eingehend», and «Ausgehend» in German, and "All", "Missed", "Incoming", and "Outgoing" in English.
- [ ] Headless test on `HubController` for each checkbox above.
