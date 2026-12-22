# 04: Talk, Teams, and plugin connect forms

**What to build:** Nextcloud Talk, Teams Org, Teams Personal, and the IPC plugin each show only their own fields, hint, and gold button. Teams Org starts in **Work**. Teams Personal starts in **Personal**. None of these forms shows color dots. Success returns to that **Account** card.

**Blocked by:** 01 Catalog-driven connect form

**Touches:** `crates/xbabel-app/src/controller/settings_catalog.rs`, `crates/xbabel-app/src/controller/connect_copy.rs`, `crates/xbabel-app/src/ui_settings/studio_cards.rs`, `crates/xbabel-app/src/ui_settings/onboarding.rs`

**Status:** ready-for-agent

- [ ] **Hub**: Talk `settings_onboarding_form` lists optional **Hub** name, Talk address, username, and app password. The gold button is «Verbinden» / «Connect». The hint names the Nextcloud app password.
- [ ] **Hub**: Teams Org and Teams Personal `settings_onboarding_form` list only the optional **Hub** name. The gold button is «Teams-Anmeldung öffnen» / «Open Teams sign-in». Teams Org connect starts in **Work**. Teams Personal connect starts in **Personal**.
- [ ] **Hub**: IPC plugin `settings_onboarding_form` lists **Hub** name, command path, and optional arguments. There is no secret field. The gold button is «Verbinden» / «Connect».
- [ ] **Hub**: Talk, Teams, and plugin forms report no connect color. ICS is not changed by this ticket.
- [ ] **Hub**: a missing Talk address, Talk username, Talk app password, or plugin command path yields a catalog sentence that names that field.
- [ ] **Settings** shell: Talk, Teams Org, Teams Personal, and plugin forms paint only those catalog fields and no color dots. The test drives the shell path that draws each form.
- [ ] **Settings** shell: a successful Talk or plugin connect returns to that **Account** card. A successful Teams connect still opens Teams sign-in and returns to that **Account** card.
- [ ] Headless test at the seam each checkbox names.
