# 03: Matrix connect form

**What to build:** Matrix connect asks for an optional **Hub** name, homeserver, MXID, access token (password login is not implemented), and optional device id. An empty device id keeps `XBABEL`. The gold button says «Verbinden». Success returns to that **Account** card.

**Blocked by:** 01 Catalog-driven connect form

**Touches:** `crates/xbabel-app/src/controller/settings_catalog.rs`, `crates/xbabel-app/src/controller/connect_copy.rs`, `crates/xbabel-app/src/ui_settings/studio_cards.rs`, `crates/xbabel-app/src/ui_settings/onboarding.rs`

**Status:** done

- [x] **Hub**: Matrix `settings_onboarding_form` lists optional **Hub** name, homeserver, MXID, access token, and optional device id. The first field is the **Hub** name, not the device id.
- [x] **Hub**: Matrix connect with a typed **Hub** name stores that name on the **Account**. An empty name still falls back to `Matrix · {MXID}`.
- [x] **Hub**: Matrix connect with an empty device id stores `XBABEL`. A typed device id is stored as typed.
- [x] **Hub**: a missing Matrix homeserver, MXID, or access token yields a catalog sentence that names that field. A Slack token sentence is not used.
- [x] **Hub**: the Matrix gold button is «Verbinden» / «Connect», not «Connect & discover calendars».
- [x] **Hub**: the Matrix hint names homeserver, MXID, and that the secret stays in the OS keyring.
- [x] **Settings** shell: the Matrix form paints those five fields and no color dots. The test drives the shell path that draws the Matrix fields.
- [x] **Settings** shell: a successful Matrix connect returns to that **Account** card.
- [x] Headless test at the seam each checkbox names.
