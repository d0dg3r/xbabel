# 06: IMAP, CardDAV, and SIP connect forms

**What to build:** IMAP, CardDAV, and SIP each show only their own fields, hint, and «Verbinden». A missing value names that field. Success returns to that **Account** card. None of these forms shows color dots.

**Blocked by:** 01 Catalog-driven connect form

**Touches:** `crates/xbabel-app/src/controller/settings_catalog.rs`, `crates/xbabel-app/src/controller/connect_copy.rs`, `crates/xbabel-app/src/ui_settings/studio_cards.rs`, `crates/xbabel-app/src/ui_settings/onboarding.rs`

**Status:** ready-for-agent

- [ ] **Hub**: IMAP `settings_onboarding_form` lists **Hub** name, IMAP host, username, and password or app password. The gold button is «Verbinden» / «Connect», not «Connect & discover calendars».
- [ ] **Hub**: CardDAV `settings_onboarding_form` lists **Hub** name, CardDAV address, username, and password or app password. The gold button is «Verbinden» / «Connect».
- [ ] **Hub**: SIP `settings_onboarding_form` lists optional **Hub** name, SIP registrar, username, and SIP password. The gold button is «Verbinden» / «Connect».
- [ ] **Hub**: IMAP, CardDAV, and SIP forms report no connect color. The Slack form is not changed by this ticket.
- [ ] **Hub**: a missing IMAP host, CardDAV address, SIP registrar, or any of those secrets yields a catalog sentence that names that field, in German and English. The sentence has no `Error:` prefix.
- [ ] **Settings** shell: IMAP, CardDAV, and SIP forms paint only those catalog fields and no color dots. The test drives the shell path that draws each form.
- [ ] **Settings** shell: a successful IMAP, CardDAV, or SIP connect returns to that **Account** card.
- [ ] Headless test at the seam each checkbox names.
