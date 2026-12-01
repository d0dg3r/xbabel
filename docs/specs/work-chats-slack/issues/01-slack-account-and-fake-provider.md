# 01: SlackAccountConfig + FakeSlackChatProvider

**What to build:** `xbabel-slack` with secret-key helpers, `FakeSlackChatProvider` implementing `ChatProvider`, and Hub `add_slack_account` that stores non-secrets in config and the user token in `SecretStore`.

**Blocked by:** None

**Status:** ready-for-agent

- [ ] Crate `xbabel-slack` + `SlackAccountConfig` (`#[serde(default)]` on HubConfig).
- [ ] Token only in keyring; `team_id` / `team_name` / `user_id` in config.
- [ ] Hub can attach the fake provider for an **Account** with `ProviderKind` Slack.
