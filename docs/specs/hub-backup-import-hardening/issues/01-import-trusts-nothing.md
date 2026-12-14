# 01: An import brings no running code and no foreign keys

**What to build:** `confirm_hub_backup_import` switches imported plugin **Account**s off, and writes only the imported **Account**s' secrets. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/hub_backup.rs`

**Status:** ready-for-agent

- [ ] `HubController` import: an imported plugin **Account** arrives with `enabled = false`.
- [ ] `HubController` import: a plugin **Account** with the same command and args as an enabled local one stays enabled.
- [ ] `HubController` import: a secret whose key belongs to no imported **Account** is not written.

## Comments
