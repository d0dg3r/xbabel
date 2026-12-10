# 03: Connect Gmail with an extra permission

**What to build:** The card of a Google **Account** in **Settings** also offers «Mail verbinden» / "Connect mail". It runs the same extra-permission path as ticket 02, for the Gmail read-only permission. After a successful consent, or at once when the grant already covers it, the Gmail **MailSource** is created: switched on, the **Account**'s **Context**, named «Gmail», fetching once right away, so its **MailMessage**s reach the person sheet. The grant keeps every permission granted before, so connecting Gmail does not break the calendar or the Google contacts.

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/source_connect.rs`, `crates/xbabel-app/src/controller/interface_language/copy_google.rs`, `crates/xbabel-app/src/ui_settings/source_connect.rs`

**Status:** done

- [x] The **Hub** answers «consent needed» with exactly the Gmail read-only permission for a Google **Account** whose grant does not cover it, and «create now» for one whose grant does.
- [x] Handing the **Hub** a successful consent stores the grant and creates the Gmail **MailSource**: switched on, the **Account**'s **Context**, named «Gmail», and fetched once right away so its **MailMessage**s reach the person sheet of a matching **Person**.
- [x] After connecting Gmail, the grant's permission record still holds the calendar and, where granted, the contacts permission.
- [x] Once the **Account** has a Gmail **MailSource**, connecting it is no longer offered. Removing it keeps the grant; connecting again answers «create now».
- [x] The «Mail verbinden» control on the Google **Account** card in `ui_settings` calls the controller. The test stays red until that file calls the controller method.
- [x] Headless test on `HubController` for each **Hub** checkbox above.

## Comments

- `SourceConnectKind::Gmail` with `google_scope` → `GOOGLE_GMAIL_READONLY_SCOPE` (ticket 04's constant). A Google **Account** with a stored grant offers `[GoogleContacts, Gmail]` minus the kinds it already has. The Gmail **MailSource** is `src-gmail-<account>`, named by `settings_gmail_source_name` (copy_google.rs, «Gmail» in both languages). Label and failure line share the Outlook arms (`OutlookMail | Gmail`): «Mail verbinden» / «Mail nicht verbunden: …».
- `finish_source_connect_consent` now merges the reported permissions into the grant's record (old `granted_scopes()` first, then new ones), so a Google answer that names only the new permission does not drop calendar or contacts. Applies to Google contacts too.
- Outside `Touches`: `copy_hub_2.rs` (label match arm for the new kind); `crates/xbabel-mail/src/sync.rs` — `MailSourceKind::Gmail` now reads through `google_token_from_secret` (grant exchanged for an access token, bare token used as is), Provider-seam tests in `crates/xbabel-mail/tests/google_grant_token.rs`; ticket 02's offer tests in `source_connect_google_tests.rs` updated for the Gmail offer and its helpers made `pub(super)` for the new `source_connect_gmail_tests.rs`.
- `ui_settings/source_connect.rs` needed no change: 01/02 already draw one control per `source_connect_offers` entry on every **Account** card and run the Hub's consent step, so the wiring test was green on first run.
