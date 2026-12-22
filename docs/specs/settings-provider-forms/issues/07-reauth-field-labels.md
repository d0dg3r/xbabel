# 07: Reauth field labels

**What to build:** «Erneut anmelden» keeps the identity as fixed text and labels the secret with the same **Provider** name as connect. Teams, ICS, and the plugin still omit reauth. Google stays browser sign-in. Slack reauth still refuses `xapp-`, `xoxb-`, and `xoxe.`.

**Blocked by:** 01 Catalog-driven connect form

**Touches:** `crates/xbabel-app/src/controller/settings_accounts/reauthentication.rs`, `crates/xbabel-app/src/controller/connect_copy.rs`, `crates/xbabel-app/src/ui_settings/accounts.rs`

**Status:** ready-for-agent

- [ ] **Hub**: `settings_account_reauthentication_form` for a secret **Account** returns the fixed identity and a secret label: Apple «App-spezifisches Passwort» / «App-specific password»; Nextcloud calendar and Talk «App-Passwort» / «App password»; Custom CalDAV, IMAP, and CardDAV «Passwort» / «Password»; SIP the SIP password label; Matrix «Matrix-Passwort» / «Matrix password»; Slack «Slack User OAuth Token».
- [ ] **Hub**: Teams Org, Teams Personal, ICS, and the plugin still offer no reauth form. Google reauth stays browser sign-in with the stored client and grows no paste field.
- [ ] **Hub**: Slack reauth of `xoxe.`, `xapp-`, or `xoxb-` leaves the stored classic token unchanged. A classic `xoxp-` still replaces the keyring secret.
- [ ] **Hub**: a failed reauth yields one catalog sentence in the active **InterfaceLanguage**, with no `Error:` prefix and no raw **Provider** payload. The **Account** id stays the same.
- [ ] **Settings** shell: the reauth secret input paints the catalog label for that **Provider**. The identity stays fixed text. The test drives the shell path that draws the reauth form.
- [ ] Headless test at the seam each checkbox names.
- [ ] If `ui_settings/accounts.rs` would pass 1200 lines, the new reauth drawing lives in the named sibling and that file only shrinks or stays.
