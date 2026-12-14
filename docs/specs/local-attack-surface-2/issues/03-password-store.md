# 03: Teams Chromium pins its key store

**What to build:** `chromium_password_store` picks KWallet on KDE and the Secret Service elsewhere; `teams_chromium_command` adds it in both modes. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/lib.rs`, `crates/xbabel-teams/src/session.rs`

**Status:** done

- [x] `chromium_password_store`: `kwallet6` or `kwallet5` on KDE, `gnome-libsecret` otherwise.
- [x] `teams_chromium_command`: the same `--password-store` with and without a window.

## Comments

- 2026-12-14: RED against a stub that said `basic` and a command without the flag. GREEN. The owner can check on their desktop that a windowless **Session** stays signed in after a restart.
