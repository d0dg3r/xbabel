# 04: The token renewal after an Outlook error runs in the background

**What to build:** An Outlook token lifetime error starts a background Graph token read for that **Account** through the Teams **Session** page reader from [network-off-the-hub-tick](../../network-off-the-hub-tick/spec.md). When the token lands, the **Hub** installs it under the write-only-on-change rule and the calendar fetch for that **Account** runs again in the background.

**Blocked by:** none

**Touches:** `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-app/src/controller/teams_graph_tokens.rs`, `crates/xbabel-app/src/ui_settings/mod.rs`, `crates/xbabel-app/src/controller/tests/`

**Status:** ready-for-agent

- [ ] **Hub**: with the fake page reader holding its token read, applying a sync result with an Outlook lifetime error returns without waiting.
- [ ] **Hub**: once the token lands, it is written to the keyring once and the calendar fetch for that **Account** is due again.
- [ ] **Hub**: a read that finds no token leaves the calendar error in place and fetches nothing again.
- [ ] `renew_graph_tokens_after_outlook_lifetime_errors` no longer reads the page synchronously.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
