# 03: One removal question at a time

**What to build:** Only one removal question is armed in **Settings**. Arming a source question disarms an armed **Account** question and any other source question. Arming an **Account** question disarms a source question. Disconnecting the **Account** stays the question on the **Account** card.

**Blocked by:** 01: Remove one source, the Account stays

**Touches:** `crates/xbabel-app/src/controller/settings_accounts.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] The **Hub** keeps a single armed removal question. Arming a source disarms an **Account** question and any other source question, and deletes nothing.
- [ ] Arming an **Account** question disarms a source question, and deletes nothing. **Account** disconnect stays available on the **Account** card.
- [ ] Headless test on `HubController` for each checkbox above.
