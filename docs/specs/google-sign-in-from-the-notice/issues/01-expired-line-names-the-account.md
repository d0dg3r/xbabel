# 01: The expired line names the Account, not its id

**What to build:** The expired, revoked, and «Testing» lines and the re-authentication form name a Google **Account** by its Google email when one is known, otherwise by its **Account** name. The internal **Account** id never shows.

**Blocked by:** none

**Touches:** `crates/xbabel-app/src/controller/google_session.rs`, `crates/xbabel-app/src/controller/google_session_tests.rs`, `crates/xbabel-app/src/controller/settings_accounts/reauthentication.rs`, `crates/xbabel-app/src/controller/settings_accounts_tests/reauth.rs`

**Status:** ready-for-agent

- [ ] **Hub**: a Google **Account** whose **CalendarSource**s carry no email reads «Die Google-Anmeldung von <Account name> ist abgelaufen …».
- [ ] **Hub**: a Google **Account** with an email keeps the email in the line.
- [ ] **Hub**: the re-authentication form of a Google **Account** without an email carries the **Account** name as its identity.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
