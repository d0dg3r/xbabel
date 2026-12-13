# 02: Private data files

**What to build:** The **Hub**'s data and config folders are 0700, and `hub.sqlite`, `config.toml`, `config.toml.bak` and **HubBackup** files are 0600 (audit B3). Existing installs are tightened on the next open or save. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/` (new private-file module, `sqlite.rs`, `config.rs`), `crates/xbabel-app/src/controller/hub_backup.rs`

**Status:** ready-for-agent

- [ ] `xbabel-store` `SqliteHubStore::open`: the database file is 0600 and its folder 0700, also when both existed with 0644/0755 before.
- [ ] `xbabel-store` `save_config`: `config.toml` and `config.toml.bak` are 0600 and the config folder 0700.
- [ ] `HubController` **HubBackup** create: the file is 0600 and the `hub-backups` folder 0700.
- [ ] `HubController` **HubBackup** import: a restored Teams profile file is 0600 and its folder 0700.

## Comments
