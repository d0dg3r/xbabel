# 02: An expired Google Session reads as "sign-in expired" and "Needs sign-in"

**What to build:** When Google refuses a Google **Account**'s grant (refresh HTTP 400 `invalid_grant`), the calendar sync notice and the **Settings** error banner show a plain sentence: the Google sign-in of that **Account** identity has expired, and «Erneut anmelden» in **Settings** fixes it. The **Settings** row says «Anmeldung nötig» / "Needs sign-in" instead of «Sync-Fehler». The cached **UnifiedEvent**s stay. Other refresh failures keep today's text. The next sync without the refusal clears the state.

**Blocked by:** 01

**Touches:** `crates/xbabel-calendar/src/google.rs`, `crates/xbabel-calendar/tests/google_provider.rs`, `crates/xbabel-app/src/controller/google_session.rs`, `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-app/src/controller/settings_accounts.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/controller/interface_language/copy_google.rs`, `crates/xbabel-app/src/ui_calendar/center.rs`

**Status:** ready-for-agent

- [ ] Provider `xbabel-calendar`: one public function classifies a Google sync error as a refused grant. It is true for the error that `refresh_access_token` returns when a local HTTP server answers 400 with `{"error":"invalid_grant"}`, and false for 401, 500, and a refused connection.
- [ ] **Hub**: after `apply_fetched_sync` with that error on a Google **CalendarSource**, the **Hub**'s shown line for that sync error names the **Account** identity, says the Google sign-in expired, and names «Erneut anmelden». It contains no JSON and no token. German and English both, Swiss spelling.
- [ ] **Hub**: the **Settings** status of that **Account** is the warning «Anmeldung nötig» / "Needs sign-in", and the error banner of its detail card shows the same shown line.
- [ ] **Hub**: a Google refresh failure that is not a refused grant keeps today's shown message and the «Sync-Fehler» status.
- [ ] **Hub**: the **UnifiedEvent**s cached for that **Account** stay listed while it is expired, and a later `apply_fetched_sync` without the refusal clears the expired state and the line.
- [ ] `settings_accounts.rs` does not grow (frozen row unchanged or lower); the new logic lives in a controller sibling.
- [ ] Shell: `ui_calendar/center.rs` builds the calendar notice from the **Hub**'s shown line for each sync error.
- [ ] Headless test at the seam each checkbox names.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
