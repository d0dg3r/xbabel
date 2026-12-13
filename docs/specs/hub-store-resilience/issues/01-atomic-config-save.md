# 01: Atomic configuration save

**What to build:** `save_config` replaces `config.toml` atomically and keeps the previous file as `config.toml.bak`. Today it truncates and rewrites the file in place, so a crash in between leaves a cut-off file (audit A1). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/config.rs`

**Status:** ready-for-agent

- [ ] `xbabel-store` `save_config`: after a save over an existing file, `config.toml` holds the new configuration and `config.toml.bak` holds the previous file byte for byte.
- [ ] `xbabel-store` `save_config`: when the write cannot complete (the temporary file cannot be created), `config.toml` keeps its previous contents, the error is returned, and no temporary file is left in the directory.
- [ ] `xbabel-store` `save_config`: the first save (no `config.toml` yet) creates `config.toml` and no `config.toml.bak`.
