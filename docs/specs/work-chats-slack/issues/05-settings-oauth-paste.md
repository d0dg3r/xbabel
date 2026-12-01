# 05: Settings OAuth / token paste + enable

**What to build:** Settings preset adds Slack **Account** (token paste v1 acceptable if OAuth loopback lands in same ticket or immediately after). Enable/disable persists. No secrets in `config.toml`.

**Blocked by:** 01

**Status:** done

- [x] Onboarding stores config non-secrets + keyring token.
- [x] Enable/disable Slack **Account**.
- [x] OAuth loopback wired or explicitly staged behind paste with Hub seam ready for PKCE follow-up in-ticket.

## Notes

- Settings preset «Slack» (`OnboardingMode::SlackChat`) pastes `team_id` / `team_name` / `user_id` / user token into Hub `add_slack_account` (token only in `SecretStore`).
- `set_slack_account_enabled` mirrors Matrix and persists without wiping the keyring token.
- Production `add_slack_account` stores config + keyring only — it does **not** attach an empty `FakeSlackChatProvider` Session.
- **Deferred (polish follow-up, reinforced):** OAuth v2 loopback + PKCE UI and live Web API **Provider**. Hub paste seam is ready; PKCE can land without changing `SlackAccountConfig` / secret-key shape.
