# 01: The Graph access token read leaves the tick

**What to build:** The Teams **Session** manager reads a running **Session**'s page through one replaceable reader. The 15-second round starts a background Graph access token read per running Teams **Session** and takes finished tokens on a later tick. The **Hub** writes a token to the keyring only when it differs from the last one it wrote for that **Account** in this run. The token refresh moves from the view into the **HubController**.

**Blocked by:** none

**Touches:** `crates/xbabel-teams/src/session.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-app/src/ui_stage.rs`, `crates/xbabel-app/src/controller/tests/`

**Status:** ready-for-agent

- [ ] **Hub**: the 15-second round with a fake page reader that holds its answer returns without waiting for the reader.
- [ ] **Hub**: a token the reader finished is in the keyring after the next tick.
- [ ] **Hub**: two rounds that read the same token write the keyring once (`CountingSecretStore`).
- [ ] **Hub**: a round whose reader finds no token deletes the keyring entry.
- [ ] **Hub**: no token is written to a file (zero-token rule, ADR-0004 / ADR-0018).
- [ ] `ui_stage.rs` calls the **HubController** token refresh; the view keeps no token logic.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
