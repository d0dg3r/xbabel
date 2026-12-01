# 01: TalkAccountConfig + FakeTalkChatProvider

**What to build:** `xbabel-talk` with secret-key helpers, `FakeTalkChatProvider` implementing `ChatProvider`, and Hub `add_talk_account` that stores non-secrets in config and the app-password in `SecretStore`.

**Blocked by:** None

**Status:** done

- [x] Crate `xbabel-talk` + `TalkAccountConfig` (`#[serde(default)]` on HubConfig).
- [x] App-password only in keyring; base URL + username in config.
- [x] Tests can attach `FakeTalkChatProvider` for an **Account** with `ProviderKind` Talk.