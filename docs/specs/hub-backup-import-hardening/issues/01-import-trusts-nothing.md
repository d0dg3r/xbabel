# 01: An import brings no running code and no foreign keys

**What to build:** `confirm_hub_backup_import` switches imported plugin **Account**s off, and writes only the imported **Account**s' secrets. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/hub_backup.rs`

**Status:** done

- [x] `HubController` import: an imported plugin **Account** arrives with `enabled = false`.
- [x] `HubController` import: a plugin **Account** with the same command and args as an enabled local one stays enabled.
- [x] `HubController` import: a secret whose key belongs to no imported **Account** is not written.

## Comments

- 2026-12-14: RED: an imported plugin stayed enabled, and a foreign key reached the keyring. GREEN: `switch_off_plugins_not_running_here` matches command and args against the enabled local plugins, and the imported config's `account_secret_keys()` is the allowlist. The tests seal their own payloads with `seal_payload`. The Teams Graph token stays in the file (see Out of Scope).
