# 04: Secrets stay out of debug output

**What to build:** Structs that hold a password, token or client secret print without it in `Debug` (audit B10). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-mail/src/imap_mail.rs`, `crates/xbabel-mail/src/carddav.rs`, `crates/xbabel-matrix/src/lib.rs`, `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-calendar/src/google.rs`

**Status:** ready-for-agent

- [ ] `xbabel-mail`: `LiveImapMailbox` and `LiveCardDavDirectory` debug output has no password.
- [ ] `xbabel-matrix`: `MatrixRestoreSession` debug output has no access token.
- [ ] `xbabel-slack`: `SlackOauthTokens` debug output has no access token.
- [ ] `xbabel-calendar`: `GoogleOAuthSecret` and `GoogleTokenResponse` debug output has no client secret, refresh token or access token.

## Comments
