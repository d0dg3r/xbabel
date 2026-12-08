# 03: «Erneut anmelden» on a Google Account opens the browser sign-in

**What to build:** On the **Settings** detail card of a Google **Account**, «Erneut anmelden» opens the same browser sign-in as connecting, with the OAuth client id and secret stored in that **Account**'s grant. On success only the refresh token of the stored grant changes. The **Account** id, label, **Context**, and every **CalendarSource** (color, default) stay. The expired state from 02 clears at once and a sync starts. A cancelled or failed sign-in keeps the old grant and shows why. The Google card shows no secret text field. CalDAV keeps its password field.

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/controller/settings_accounts/reauthentication.rs`, `crates/xbabel-app/src/controller/settings_accounts_tests/reauth.rs`, `crates/xbabel-app/src/ui_settings/accounts.rs`, `crates/xbabel-app/src/ui_settings/onboarding.rs`, `crates/xbabel-app/src/ui_settings/google_sign_in.rs`, `crates/xbabel-app/src/controller/interface_language/copy_google.rs`

**Status:** ready-for-agent

- [ ] **Hub**: the re-authentication form of a Google **Account** is a browser sign-in and carries the stored client id and client secret; the form of a CalDAV **Account** is still the secret field.
- [ ] **Hub**: the Google re-authentication commit takes a refresh token and replaces only that field of the stored grant. The client id, client secret, token endpoint, **Account** id, label, **Context**, and each **CalendarSource** with its color and default stay unchanged.
- [ ] **Hub**: the commit refuses an **Account** that is not Google and an empty refresh token, and leaves the keyring unchanged.
- [ ] **Hub**: after the commit the expired Google **Session** of that **Account** is cleared (when 02 has landed on the integration tip).
- [ ] Shell: the browser sign-in exists once, in `ui_settings/google_sign_in.rs`; `ui_settings/onboarding.rs` (connect) and `ui_settings/accounts.rs` («Erneut anmelden») both call it. `ui_settings/accounts.rs` shows no secret field for a Google **Account**, calls the **Hub** commit on success, triggers a sync, and shows the failure text on error.
- [ ] No refresh token, access token, or client secret is written to config, SQLite, logs, or a **DiagnosticEvent**.
- [ ] Headless test at the seam each checkbox names.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
