# 02: «Erneut anmelden» in both notices

**What to build:** The yellow banner of an expired Google **Account** on the **Settings** detail card and the calendar's red sync notice carry a «Erneut anmelden» button that opens the Google browser sign-in for that **Account**. The calendar notice carries one button per expired Google **Account**, labelled with the **Account** name when there is more than one.

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/controller/google_session.rs`, `crates/xbabel-app/src/controller/google_session_tests.rs`, `crates/xbabel-app/src/ui_settings/accounts.rs`, `crates/xbabel-app/src/ui_calendar/center.rs`

**Status:** ready-for-agent

- [ ] **Hub**: an expired Google **Account** has a sign-in offer with its id and name; the offers follow the configuration order.
- [ ] **Hub**: a Google **Account** with only a non-refusal sync error, and an **Account** after a successful sign-in again, have no offer.
- [ ] **Hub**: the detail card's **Account** reports whether it has an offer.
- [ ] Shell: the yellow banner and the calendar notice render the button with the «Erneut anmelden» action label; a click runs the browser sign-in the card action runs.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
