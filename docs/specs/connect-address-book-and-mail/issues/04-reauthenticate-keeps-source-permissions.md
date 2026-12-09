# 04: «Neu authentifizieren» asks for the permissions of existing sources

**What to build:** «Neu authentifizieren» / "Reauthenticate" on a Google **Account** asks Google for the calendar permission plus the permission of every Google People **AddressBookSource** and Gmail **MailSource** that still exists on that **Account**. It does not ask for a permission whose source was removed. After the new sign-in, contacts and Gmail keep fetching without a second click, and the stored grant's permission record matches what Google reported.

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/source_connect.rs`, `crates/xbabel-app/src/ui_settings/google_sign_in.rs`, `crates/xbabel-app/src/ui_settings/accounts.rs`

**Status:** ready-for-agent

- [ ] For a Google **Account** with no contacts or mail source, the **Hub** gives «Neu authentifizieren» the calendar permission only.
- [ ] For a Google **Account** with a Google People **AddressBookSource** and a Gmail **MailSource**, the **Hub** gives «Neu authentifizieren» the calendar, contacts, and Gmail read-only permissions.
- [ ] After a source was removed, its permission is no longer in the set «Neu authentifizieren» asks for.
- [ ] Handing the **Hub** the new grant replaces the stored grant and its permission record, and the existing sources keep their configuration.
- [ ] The «Neu authentifizieren» browser sign-in in `ui_settings` requests the permission set the controller returned. The test stays red until that file calls the controller method.
- [ ] Headless test on `HubController` for each **Hub** checkbox above.
