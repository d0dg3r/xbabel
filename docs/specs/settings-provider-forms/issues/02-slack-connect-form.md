# 02: Slack connect form

**What to build:** Slack connect asks only for an optional **Hub** name and a Slack user OAuth token. There is no URL field and no typed `oauth`. The browser sign-in control stays hidden unless a Slack client id and client secret are already available. A classic `xoxp-` token still connects. `xapp-`, `xoxb-`, and `xoxe.` stay refused. Success returns to that **Account** card.

**Blocked by:** 01 Catalog-driven connect form

**Touches:** `crates/xbabel-app/src/controller/settings_catalog.rs`, `crates/xbabel-app/src/controller/connect_copy.rs`, `crates/xbabel-app/src/controller/settings_slack.rs`, `crates/xbabel-app/src/ui_settings/studio_cards.rs`, `crates/xbabel-app/src/ui_settings/onboarding.rs`

**Status:** ready-for-agent

- [ ] **Hub**: Slack `settings_onboarding_form` lists only the optional **Hub** name and the secret field labelled as the Slack user OAuth token. The URL field is absent. Google client id stays absent on the Slack form.
- [ ] **Hub**: Slack connect with a classic `xoxp-` token and empty URL still stores team id, team name, and user id from `auth.test`, keeps the token only in `SecretStore`, and attaches the live Slack **Provider**.
- [ ] **Hub**: Slack paste of `xapp-`, `xoxb-`, or `xoxe.` does not create a Slack **Account** and does not write a keyring secret.
- [ ] **Hub**: Slack browser sign-in is offered only when a Slack client id and client secret are already available. With those values missing, the Slack form does not start OAuth and does not ask for a typed `oauth`.
- [ ] **Hub**: a missing Slack token yields a catalog sentence that names the Slack user OAuth token, in German and English. The sentence has no `Error:` prefix.
- [ ] **Hub**: the Slack hint names OAuth & Permissions, `xoxp-`, token rotation off, refusal of `xoxe.`, and the user scopes `groups:read`, `groups:history`, `groups:write`, `im:read`, `im:history`, `im:write`, `mpim:read`, `mpim:history`, `mpim:write`, `chat:write`, and `users:read`.
- [ ] **Hub**: the Slack gold button stays «Verbinden» / «Connect».
- [ ] **Settings** shell: the Slack form paints no URL input. The test drives the shell path that draws the Slack fields.
- [ ] **Settings** shell: a successful Slack paste returns to that **Account** card. A leftover Apple iCloud address is not on the Slack form after the switch from ticket 01.
- [ ] Headless test at the seam each checkbox names.
