# 02: Private data files

**What to build:** The **Hub**'s data and config folders are 0700, and `hub.sqlite`, `config.toml`, `config.toml.bak` and **HubBackup** files are 0600 (audit B3). Existing installs are tightened on the next open or save. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/` (new private-file module, `sqlite.rs`, `config.rs`), `crates/xbabel-app/src/controller/hub_backup.rs`

**Status:** done

- [x] `xbabel-store` `SqliteHubStore::open`: the database file is 0600 and its folder 0700, also when both existed with 0644/0755 before.
- [x] `xbabel-store` `save_config`: `config.toml` and `config.toml.bak` are 0600 and the config folder 0700.
- [x] `HubController` **HubBackup** create: the file is 0600 and the `hub-backups` folder 0700.
- [x] `HubController` **HubBackup** import: a restored Teams profile file is 0600 and its folder 0700.

## Comments

Done. New `xbabel_store::private_files` (`private_dir_all`, `private_file`, `create_private`, `write_private`). `SqliteHubStore::open`, `save_config` (temp file and `.bak`), the **HubBackup** create and the profile restore of a confirmed import use it. Tests: `crates/xbabel-store/tests/private_files.rs` and `controller/hub_backup_tests/private.rs`, all RED at 0644 first. No process-wide umask (see spec).
