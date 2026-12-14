# 01: Talk and Matrix credentials only over https or to this machine

**What to build:** Talk requests and the Matrix restore session check `may_carry_credentials`. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-talk/src/lib.rs`, `crates/xbabel-matrix/src/lib.rs`

**Status:** done

- [x] `TalkHttpChatProvider`: a plain-http base URL to another host is refused before any request.
- [x] `prepare_restore_session`: a plain-http homeserver on another host is refused; loopback is accepted.

## Comments

- 2026-12-14: RED: Talk tried to connect, and Matrix accepted the http homeserver. GREEN with `credentialed_url` and the check in `prepare_restore_session`. The existing Talk loopback test server still passes.
