# 11: Dial field and SpeedDial

**What to build:** The idle **Calls** surface has a dial field and **SpeedDial**. A phone number offers only enabled SIP **Account**s in the active **Context**. A name or email offers only call-capable **Account**s in the active **Context** that can reach that person. One match places the **Call** with no extra step. Several matches wait for a choice. No match places nothing and shows one sentence in the active **InterfaceLanguage**. Saving the current target stores a **SpeedDial** on that **Account**. A **SpeedDial** places on its stored **Account** when that **Account** can still place it, and otherwise uses the same matching rule. Removing an **Account** removes its **SpeedDial**s. **SpeedDial**s are in a **HubBackup**. The active **Context** hides **SpeedDial**s from other **Context**s. Only one **Call** runs at a time.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/config.rs`, `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/ui_call_cockpit.rs`

**Status:** ready-for-agent

- [ ] The **Hub** offers only enabled SIP **Account**s in the active **Context** for a phone number, and no Teams **Account**. It offers only call-capable **Account**s in the active **Context** that can reach the person for a name or email, and no SIP **Account** for that person.
- [ ] One matching **Account** places the **Call** on it. Two or more wait until one is chosen. Zero places no **Call** and exposes one sentence in the active **InterfaceLanguage**.
- [ ] Saving the current target and **Account** creates a **SpeedDial**. Using it places the **Call** on that **Account** while the **Account** can still place it. When that **Account** is disabled, the same matching rule as a fresh dial runs.
- [ ] Removing an **Account** removes its **SpeedDial**s and leaves another **Account**'s **SpeedDial**s in place. A **SpeedDial** whose **Account** is outside the active **Context** is hidden.
- [ ] A **HubBackup** restores **SpeedDial**s. A backup that lacks them restores none. Placing a **Call** from the field while one **Call** is up still follows the existing single-**Call** rule.
- [ ] Headless test on `HubController` for each checkbox above.
