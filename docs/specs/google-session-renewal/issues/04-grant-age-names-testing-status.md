# 04: A refused grant at least 7 days old names the «Testing» publishing status

**What to build:** The stored Google grant records when it was granted, at connect and at «Erneut anmelden». When Google refuses a grant that was granted 7 days or more before the refusing sync, the expired line adds that Google ends grants of an OAuth client in the publishing status «Testing» after 7 days, and that publishing the app in the Google Cloud Console (Google Auth Platform → Audience) stops it. A refusal under 7 days says the access was revoked, without that hint. A grant without a grant time shows the plain expired line from 02.

**Blocked by:** 02, 03

**Touches:** `crates/xbabel-calendar/src/google.rs`, `crates/xbabel-app/src/controller/google_session.rs`, `crates/xbabel-app/src/controller/settings_accounts/reauthentication.rs`, `crates/xbabel-app/src/ui_settings/google_sign_in.rs`, `crates/xbabel-app/src/controller/interface_language/copy_google.rs`

**Status:** ready-for-agent

- [ ] Provider `xbabel-calendar`: the stored Google grant has an optional grant time in epoch seconds; a stored grant JSON without it still parses, and one with it round-trips.
- [ ] **Hub**: the Google re-authentication commit takes the grant time as a parameter and stores it; the controller reads no wall clock (controller wall-clock guard).
- [ ] **Hub**: a refusal applied with a sync time 7 days or more after the grant time gives the expired line plus the «Testing» hint and the publish step; under 7 days the line says the access was revoked and carries no «Testing» hint; without a grant time it is the plain expired line. German and English both.
- [ ] Shell: connecting and «Erneut anmelden» both store the grant time through `ui_settings/google_sign_in.rs`.
- [ ] Headless test at the seam each checkbox names.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
