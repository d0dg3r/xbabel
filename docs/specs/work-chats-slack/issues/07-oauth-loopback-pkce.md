# 07: Slack OAuth loopback PKCE

**What to build:** Settings can start Slack OAuth v2 (`user_scope`) via loopback listener (Google PKCE pattern). `client_id` may ship in config/binary; `client_secret` + tokens only in keyring. Token paste remains.

**Blocked by:** 06 — live provider attach path

**Status:** done

## Acceptance

- [x] Authorize URL + `oauth.v2.access` exchange (PKCE `code_verifier`) with mock token endpoint in tests.
- [x] Successful OAuth writes `SlackAccountConfig` non-secrets + user token in `SecretStore` and attaches live provider.
- [x] No secrets in `config.toml`.
- [x] Settings: URL «oauth» + Client-ID/Secret (or `XBABEL_SLACK_CLIENT_*`) opens loopback PKCE; paste path unchanged.
