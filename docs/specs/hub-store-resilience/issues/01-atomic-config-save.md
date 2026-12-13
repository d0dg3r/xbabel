# 01: Atomic configuration save

**What to build:** `save_config` replaces `config.toml` atomically and keeps the previous file as `config.toml.bak`. Today it truncates and rewrites the file in place, so a crash in between leaves a cut-off file (audit A1). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/config.rs`

**Status:** done

- [x] `xbabel-store` `save_config`: after a save over an existing file, `config.toml` holds the new configuration and `config.toml.bak` holds the previous file byte for byte.
- [x] `xbabel-store` `save_config`: when the write cannot complete (the temporary file cannot be created), `config.toml` keeps its previous contents, the error is returned, and no temporary file is left in the directory.
- [x] `xbabel-store` `save_config`: the first save (no `config.toml` yet) creates `config.toml` and no `config.toml.bak`.

## Comments

- 2026-12-13: Done. `save_config` writes `config.toml.tmp.<pid>`, syncs it, copies the old file to `config.toml.bak` (`config_backup_path`), renames over `config.toml` and syncs the directory. Tests in `crates/xbabel-store/tests/config_save.rs`: the `.bak` test went RED (no `.bak`) then GREEN; the failed-write test was RED against the old in-place write (it reported no error), GREEN after; the first-save test is a guard that was green on arrival (the old write made no `.bak` either).
