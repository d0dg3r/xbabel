# 02: Stronger sealing for new HubBackups

**What to build:** New **HubBackup**s use `XBHB2` with Argon2id 64 MiB / three passes and need a passphrase of at least 12 characters; `XBHB1` files still open. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/hub_backup.rs`, `crates/xbabel-app/src/controller/interface_language/`

**Status:** ready-for-agent

- [ ] `HubController` create: a new file starts with `XBHB2`.
- [ ] `HubController` import: an `XBHB1` file sealed with the old parameters still opens.
- [ ] `HubController` create: a passphrase under 12 characters is refused with catalog copy.

## Comments
