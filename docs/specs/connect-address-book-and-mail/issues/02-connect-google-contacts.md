# 02: Connect Google contacts with an extra permission

**What to build:** The card of a Google **Account** in **Settings** offers «Adressbuch verbinden» / "Connect address book". When the **Account**'s grant does not yet cover the read-write contacts permission, the click opens the browser and asks Google for exactly that permission, asking Google to keep the permissions already granted. The calendar sign-in and onboarding keep asking for the calendar only. After a successful consent the new grant is stored in the keyring and the Google People **AddressBookSource** is created: switched on, the **Account**'s **Context**, named «Google Kontakte» / "Google contacts", fetching once right away, so its **Person**s appear in **Personen**. A cancelled or failed consent creates no source and says so on the **Account** card. When the grant already covers contacts, no browser opens and the source is created at once.

The stored grant now records the permissions Google reported at the code exchange. A grant stored before this feature, without that record, counts as calendar-only. **HubBackup** carries the record with the grant. Removing the Google People **AddressBookSource** keeps the grant and its record, so reconnecting needs no consent. Removing the **Account** revokes and deletes the grant as today.

The Google setup documentation names the People API, the Gmail API, and the contacts and Gmail read-only permissions to add to the consent screen of the user's own Google Cloud project.

**Blocked by:** 01

**Touches:** `crates/xbabel-calendar/src/google.rs`, `crates/xbabel-app/src/controller/source_connect.rs`, `crates/xbabel-app/src/controller/hub_backup.rs`, `crates/xbabel-app/src/controller/interface_language/copy_google.rs`, `crates/xbabel-app/src/ui_settings/source_connect.rs`, `crates/xbabel-app/src/ui_settings/google_sign_in.rs`, `crates/xbabel-app/src/main.rs`, `docs/setup/google-cloud.md` (new)

**Status:** ready-for-agent

- [ ] **Provider** (`xbabel-calendar`): the Google authorization URL carries the requested permission set and asks Google to include granted permissions; the calendar-only URL used by onboarding is unchanged in what it asks for.
- [ ] **Provider** (`xbabel-calendar`): against an HTTP double, the code exchange returns the permissions Google reported, and the stored grant keeps them. A stored grant without that record reads as calendar-only.
- [ ] The **Hub** answers «consent needed» with exactly the contacts permission for a Google **Account** whose grant does not cover it, and «create now» for one whose grant does.
- [ ] Handing the **Hub** a successful consent stores the new grant in the in-memory secret store and creates the Google People **AddressBookSource**: switched on, the **Account**'s **Context**, named «Google Kontakte» / "Google contacts", and fetched once right away so its entries become **Person**s.
- [ ] A cancelled or failed consent leaves the configuration and the stored grant unchanged and shows the failure on the **Account** card.
- [ ] Once the **Account** has a Google People **AddressBookSource**, connecting it is no longer offered.
- [ ] Removing that **AddressBookSource** keeps the grant and its permission record; connecting again answers «create now». Removing the **Account** still deletes the grant.
- [ ] A **HubBackup** export and import keeps the permission record on the grant.
- [ ] The «Adressbuch verbinden» control on the Google **Account** card in `ui_settings` calls the controller, the browser sign-in requests the permission set the controller returned, and `main.rs` hands the resulting grant back to the controller. The test stays red until those files call the controller methods.
- [ ] The Google setup documentation lists the People API, the Gmail API, and both permissions.
- [ ] Headless test on `HubController` for each **Hub** checkbox above.
