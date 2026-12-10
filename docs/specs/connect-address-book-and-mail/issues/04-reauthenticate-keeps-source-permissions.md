# 04: «Neu authentifizieren» asks for the permissions of existing sources

**What to build:** «Neu authentifizieren» / "Reauthenticate" on a Google **Account** asks Google for the calendar permission plus the permission of every Google People **AddressBookSource** and Gmail **MailSource** that still exists on that **Account**. It does not ask for a permission whose source was removed. After the new sign-in, contacts and Gmail keep fetching without a second click, and the stored grant's permission record matches what Google reported.

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/source_connect.rs`, `crates/xbabel-app/src/ui_settings/google_sign_in.rs`, `crates/xbabel-app/src/ui_settings/accounts.rs`

**Status:** done

- [x] For a Google **Account** with no contacts or mail source, the **Hub** gives «Neu authentifizieren» the calendar permission only.
- [x] For a Google **Account** with a Google People **AddressBookSource** and a Gmail **MailSource**, the **Hub** gives «Neu authentifizieren» the calendar, contacts, and Gmail read-only permissions.
- [x] After a source was removed, its permission is no longer in the set «Neu authentifizieren» asks for.
- [x] Handing the **Hub** the new grant replaces the stored grant and its permission record, and the existing sources keep their configuration.
- [x] The «Neu authentifizieren» browser sign-in in `ui_settings` requests the permission set the controller returned. The test stays red until that file calls the controller method.
- [x] Headless test on `HubController` for each **Hub** checkbox above.

## Comments

- Reauth API: `HubController::settings_google_reauthentication_scopes(account) -> Vec<String>` in `controller/source_connect.rs` — calendar always, plus `GOOGLE_CONTACTS_SCOPE` for a Google People **AddressBookSource** and `GOOGLE_GMAIL_READONLY_SCOPE` for a Gmail **MailSource** still on the **Account** (derived from config, so ticket 03's Gmail source is covered without further work). `sign_google_account_in_again` (`ui_settings/accounts.rs`) runs `start_google_browser_consent` with that set; onboarding still uses the calendar-only `start_google_browser_sign_in`.
- `commit_settings_account_google_reauthentication(account, refresh_token, granted_scopes, granted_at)` now takes the permissions Google reported and stores them as the grant's `scopes` record (an empty slice = calendar-only record).
- Outside `Touches`: `GOOGLE_GMAIL_READONLY_SCOPE` added to `xbabel-calendar/src/google.rs` (ticket 03 should use it, not add a second constant); the commit change lives in `controller/settings_accounts/reauthentication.rs`; existing call sites in `settings_accounts_tests/reauth.rs` and `google_session_tests.rs` pass `&[]`.
