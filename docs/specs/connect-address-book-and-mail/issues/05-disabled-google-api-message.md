# 05: A switched-off Google API reads as a sentence with a link

**What to build:** When the user's own Google Cloud project has the People API or the Gmail API switched off, Google refuses with «service disabled». The source in **Settings** then shows a sentence that names that API and links the page that switches it on, in `Deutsch CH` and `English`. Every other Google or Graph error keeps its current copy.

**Blocked by:** 02

**Touches:** `crates/xbabel-mail/src/google.rs`, `crates/xbabel-mail/src/sync.rs`, `crates/xbabel-app/src/controller/interface_language/copy_google.rs`, `crates/xbabel-app/src/controller/interface_language/copy_hub_2.rs`

**Status:** done

- [x] **Provider** (`xbabel-mail`): against an HTTP double, the Google People adapter turns Google's «service disabled» refusal into the disabled-API error that names the People API and carries the activation link Google returned.
- [x] **Provider** (`xbabel-mail`): the Gmail adapter does the same for the Gmail API.
- [x] **Provider** (`xbabel-mail`): any other 403 or HTTP error from either adapter keeps its current error.
- [x] The **Hub** shows a Google People or Gmail source that failed this way with a sentence naming the API and the link, in `Deutsch CH` and in `English`, not a raw HTTP status.
- [x] Headless test on `HubController` for the **Hub** checkbox above.

## Comments

- Provider API: `xbabel_mail::google::{GoogleApi, GoogleApiDisabled}`. A 403 whose `error.details[]` has a `type.googleapis.com/google.rpc.ErrorInfo` with `reason: "SERVICE_DISABLED"` and a non-empty `metadata.activationUrl` becomes `GoogleApiDisabled { api, activation_url }`; the API comes from the adapter that called it (People: list, find, create/update/delete; Gmail: list, meta, body), not from `metadata.service`. It travels as the error message `Google API disabled: <People API|Gmail API> <url>` (`message()` / `from_message`); any other refusal keeps `People HTTP …` / `Gmail … HTTP …`.
- Hub: `settings_shown_message` (copy_hub_2.rs) reads that message first and returns `settings_google_api_disabled` (copy_google.rs). So the Gmail status line (`settings_mail_source_status`) and the sync notice (`apply_mail_sync` / `apply_source_fetch`) both show the sentence with the link as plain text. A Google People **AddressBookSource** has no status line of its own in `ui_settings/accounts.rs`; it shows through the sync notice. A per-source line under address-book rows would touch `ui_settings/accounts.rs` (ticket 04's file) and is left out.
- `sync.rs` needed no change. The Hub test registers `controller/tests/google_api_disabled.rs` in `controller/tests/mod.rs`. Google's error shape is taken from the ticket brief and Google's `ErrorInfo` / AIP-193 format; Context7 was not available in this session.
- Gmail still sends the raw stored secret as bearer (ticket 03); the Hub tests use a bare token in the keyring, which both paths accept.
