# 03: Replace an Account secret

**What to build:** An **Account** whose secret lives in the OS keyring or in an OAuth grant offers «Erneut anmelden» / "Sign in again" on the **Settings** detail card. The form shows the current identity as fixed text and replaces only the secret, keeping the same **Account** id. Teams keeps «Anmeldefenster öffnen» and does not gain this action. A plugin or a read-only ICS **Account** with nothing to replace omits it. No token is written to plain config, logs, or SQLite.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/settings_accounts.rs`, `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] The **Hub** offers «Erneut anmelden» only for an **Account** with a replaceable keyring secret or OAuth grant.
- [ ] Committing it keeps the **Account** id and the **Provider** identity, and the keyring holds the new secret.
- [ ] Teams, a plugin, and a secret-less ICS **Account** do not offer the action.
- [ ] No Teams token, cookie, or client secret is written to plain config, logs, or SQLite.
- [ ] Headless test on `HubController` for each checkbox above.
