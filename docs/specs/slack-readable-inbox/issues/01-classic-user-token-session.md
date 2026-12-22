# 01: Classic user token Session in Settings

**What to build:** Connecting a Slack **Account** in **Settings** accepts a classic user token (`xoxp-`) and an optional label. Team id, team name, and user id come from `auth.test`. App-Level, bot, and rotated tokens are refused. The token stays in the OS keyring. OAuth still starts when the URL is `oauth`. The connect button says «Verbinden». The hint names the required user scopes. A successful add attaches the live Slack **Provider**.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-app/src/ui_settings/onboarding.rs`, `crates/xbabel-app/src/ui_settings/studio_cards.rs`, `crates/xbabel-app/src/controller/settings_catalog.rs`, `crates/xbabel-app/src/controller/connect_copy.rs`

**Status:** ready-for-agent

- [ ] Slack **Provider**: mock HTTP `auth.test` with `ok` and a user id is Connected; `ok` without a user id is Offline. The test names `xbabel-slack`.
- [ ] Slack **Provider**: a token starting with `xapp-`, `xoxb-`, or `xoxe.` is refused before any list call. A classic `xoxp-` is accepted. The test names `xbabel-slack`.
- [ ] **Hub**: paste with only the user token (optional label) stores team id, team name, and user id from `auth.test` in config, the token only in `SecretStore`, and attaches the live Slack **Provider**. `config.toml` does not contain the token.
- [ ] **Hub**: paste of `xapp-`, `xoxb-`, or `xoxe.` does not create a Slack **Account** and does not write a keyring secret.
- [ ] **Hub**: URL `oauth` still starts Slack loopback PKCE; paste without `oauth` still uses the token path.
- [ ] **Settings** shell: Slack required fields are the optional label and the secret; team id and user id are not required. The connect control reads «Verbinden» / «Connect». The hint names `groups:read`, `groups:history`, `groups:write`, `im:read`, `im:history`, `im:write`, `mpim:read`, `mpim:history`, `mpim:write`, `chat:write`, and `users:read`. The test drives the shell path that paints those strings, not only the catalog helper.
- [ ] Headless test at the seam each checkbox names.
