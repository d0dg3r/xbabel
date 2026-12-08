# 01: Move re-authentication into a child module of settings_accounts

**What to build:** Prefactor, no behavior change. `settings_accounts.rs` is frozen (see `docs/agents/file-shape.md`), and tickets 02 to 04 change re-authentication and the **Account** status. Re-authentication (whether «Erneut anmelden» is offered, the form, the commit, the keyring keys it replaces, the Google grant replacement) moves into a child module of `settings_accounts`, with its tests next to it. The `HubController` methods keep their names. The frozen file shrinks, and its row in `scripts/guard-allowlists/rust-file-ceilings.txt` drops to the new `wc -l`.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/settings_accounts.rs`, `crates/xbabel-app/src/controller/settings_accounts/reauthentication.rs`, `crates/xbabel-app/src/controller/settings_accounts_tests/reauth.rs`, `scripts/guard-allowlists/rust-file-ceilings.txt`, `docs/agents/code-matrix.md`

**Status:** ready-for-agent

- [ ] The existing `HubController` re-authentication tests (`settings_accounts_tests/reauth.rs`) pass unchanged against the moved code: the **Hub** offers «Erneut anmelden» for the same **Account**s, and the commit keeps the **Account** id and replaces only the secret.
- [ ] `settings_accounts.rs` is shorter than before, and its ceiling row equals the new `wc -l`.
- [ ] `docs/agents/code-matrix.md` names the child module for re-authentication.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
