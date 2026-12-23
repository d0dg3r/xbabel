# 02: Stronger sealing for new HubBackups

**What to build:** New **HubBackup**s use `XBHB2` with Argon2id 64 MiB / three passes and need a passphrase of at least 12 characters; `XBHB1` files still open. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/hub_backup.rs`, `crates/xbabel-app/src/controller/interface_language/`

**Status:** done

- [x] `HubController` create: a new file starts with `XBHB2`.
- [x] `HubController` import: an `XBHB1` file sealed with the old parameters still opens.
- [x] `HubController` create: a passphrase under 12 characters is refused with catalog copy.

## Comments

- 2026-12-14: RED: the new file started with `XBHB1`, and an 11-character passphrase was accepted. GREEN: `XBHB2` with Argon2id 64 MiB / t=3; `XBHB1` opens with its old parameters (a test seals one the old way). `duplicate_name_is_refused…` now uses a passphrase of 12 characters.
