# 05: Calendar connect forms

**What to build:** Apple iCloud, Google, Nextcloud, Custom CalDAV, and ICS each show only their own fields, hint, and gold button. Only Apple iCloud starts with `https://caldav.icloud.com`. Color dots appear only on ICS connect. Google and CalDAV return to the **Account** card only after browser sign-in or discovery succeeds.

**Blocked by:** 01 Catalog-driven connect form

**Touches:** `crates/xbabel-app/src/controller/settings_catalog.rs`, `crates/xbabel-app/src/controller/connect_copy.rs`, `crates/xbabel-app/src/ui_settings/studio_cards.rs`, `crates/xbabel-app/src/ui_settings/onboarding.rs`

**Status:** ready-for-agent

- [ ] **Hub**: Apple iCloud `settings_onboarding_form` lists **Hub** name, CalDAV address, Apple ID, and app-specific password. The address starts as `https://caldav.icloud.com`. The gold button is «Kalender laden» / «Load calendars». The hint names the app-specific password from account.apple.com.
- [ ] **Hub**: Google `settings_onboarding_form` lists **Hub** name, OAuth client id, and optional client secret. The gold button is «Google-Anmeldung starten» / «Start Google sign-in». The hint names the OAuth client id. Slack token fields stay absent.
- [ ] **Hub**: Nextcloud calendar `settings_onboarding_form` lists **Hub** name, Nextcloud address, username, and app password. Custom CalDAV lists **Hub** name, CalDAV address, username, and password. Both gold buttons are «Kalender laden» / «Load calendars». Neither address starts as `https://caldav.icloud.com`.
- [ ] **Hub**: ICS `settings_onboarding_form` lists **Hub** name, ICS address, and color. There is no secret field. The gold button is «ICS hinzufügen» / «Add ICS». The chosen color is the color stored on that ICS **CalendarSource**.
- [ ] **Hub**: Apple iCloud, Google, Nextcloud, Custom CalDAV, Teams Org, and Teams Personal report no connect color. Color stays on the **Account** card after those **Account**s exist.
- [ ] **Hub**: a missing Apple ID, Google client id, Nextcloud address, CalDAV username, or ICS address yields a catalog sentence that names that field.
- [ ] **Settings** shell: each calendar form paints only its catalog fields. Color dots paint only on ICS. The test drives the shell path that draws each form.
- [ ] **Settings** shell: a successful ICS connect returns to that **Account** card. Google returns to the card only after browser sign-in succeeds. Apple iCloud, Nextcloud, and Custom CalDAV return only after discovery succeeds. A cancelled Google browser does not create a Google **Account**.
- [ ] Headless test at the seam each checkbox names.
