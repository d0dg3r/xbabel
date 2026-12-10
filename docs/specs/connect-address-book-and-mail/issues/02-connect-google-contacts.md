# 02: Connect Google contacts with an extra permission

**What to build:** The card of a Google **Account** in **Settings** offers «Adressbuch verbinden» / "Connect address book". When the **Account**'s grant does not yet cover the read-write contacts permission, the click opens the browser and asks Google for exactly that permission, asking Google to keep the permissions already granted. The calendar sign-in and onboarding keep asking for the calendar only. After a successful consent the new grant is stored in the keyring and the Google People **AddressBookSource** is created: switched on, the **Account**'s **Context**, named «Google Kontakte» / "Google contacts", fetching once right away, so its **Person**s appear in **Personen**. A cancelled or failed consent creates no source and says so on the **Account** card. When the grant already covers contacts, no browser opens and the source is created at once.

The stored grant now records the permissions Google reported at the code exchange. A grant stored before this feature, without that record, counts as calendar-only. **HubBackup** carries the record with the grant. Removing the Google People **AddressBookSource** keeps the grant and its record, so reconnecting needs no consent. Removing the **Account** revokes and deletes the grant as today.

The Google setup documentation names the People API, the Gmail API, and the contacts and Gmail read-only permissions to add to the consent screen of the user's own Google Cloud project.

**Blocked by:** 01

**Touches:** `crates/xbabel-calendar/src/google.rs`, `crates/xbabel-app/src/controller/source_connect.rs`, `crates/xbabel-app/src/controller/hub_backup.rs`, `crates/xbabel-app/src/controller/interface_language/copy_google.rs`, `crates/xbabel-app/src/ui_settings/source_connect.rs`, `crates/xbabel-app/src/ui_settings/google_sign_in.rs`, `crates/xbabel-app/src/main.rs`, `docs/setup/google-cloud.md` (new)

**Status:** done

- [x] **Provider** (`xbabel-calendar`): the Google authorization URL carries the requested permission set and asks Google to include granted permissions; the calendar-only URL used by onboarding is unchanged in what it asks for.
- [x] **Provider** (`xbabel-calendar`): against an HTTP double, the code exchange returns the permissions Google reported, and the stored grant keeps them. A stored grant without that record reads as calendar-only.
- [x] The **Hub** answers «consent needed» with exactly the contacts permission for a Google **Account** whose grant does not cover it, and «create now» for one whose grant does.
- [x] Handing the **Hub** a successful consent stores the new grant in the in-memory secret store and creates the Google People **AddressBookSource**: switched on, the **Account**'s **Context**, named «Google Kontakte» / "Google contacts", and fetched once right away so its entries become **Person**s.
- [x] A cancelled or failed consent leaves the configuration and the stored grant unchanged and shows the failure on the **Account** card.
- [x] Once the **Account** has a Google People **AddressBookSource**, connecting it is no longer offered.
- [x] Removing that **AddressBookSource** keeps the grant and its permission record; connecting again answers «create now». Removing the **Account** still deletes the grant.
- [x] A **HubBackup** export and import keeps the permission record on the grant.
- [x] The «Adressbuch verbinden» control on the Google **Account** card in `ui_settings` calls the controller, the browser sign-in requests the permission set the controller returned, and `main.rs` hands the resulting grant back to the controller. The test stays red until those files call the controller methods.
- [x] The Google setup documentation lists the People API, the Gmail API, and both permissions.
- [x] Headless test on `HubController` for each **Hub** checkbox above.

## Comments

- Connect API for 03/04: `HubController::source_connect_step(account, kind) -> Option<SourceConnectStep>` (`CreateNow` | `GoogleConsent(GoogleConsentRequest { client_id, client_secret, scopes })`); `connect_account_source` creates only on `CreateNow`; the shell runs the consent and hands `finish_source_connect_consent(account, kind, Result<GoogleConsentGrant, String>)` back (stores the grant with `scopes`, creates the source, queues the first fetch; a failure or a grant without the needed scope sets `settings_source_connect_status(account)`). The permission per kind is `google_scope(kind)` in `controller/source_connect.rs`.
- Grant record: `GoogleOAuthSecret::scopes` (serde default, skipped when empty), read through `granted_scopes()` / `covers(scope)`; an empty record is calendar-only. `PkceSession::consent_url(client, redirect, scopes)` adds `include_granted_scopes=true`; `authorize_url` stays calendar-only.
- Outside `Touches`: `xbabel-mail` now depends on `xbabel-calendar`; the Google People fetch exchanges the stored grant for an access token (it used the grant JSON as bearer before). Gmail still reads the raw secret — ticket 03 should switch `MailSourceKind::Gmail` to `google_token_from_secret`.
