# 02: Configuration defaults, recovery and StartNotice

**What to build:** A configuration missing a top-level field takes that field's default (audit A3). A configuration that does not parse no longer panics the start (audit A2): the **Hub** moves it aside, starts from `config.toml.bak` or defaults, and shows a **StartNotice** in the shell status line. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `crates/xbabel-store/src/config.rs`, `crates/xbabel-store/src/lib.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/controller/start_notice.rs`, `crates/xbabel-app/src/ui_stage.rs`, copy catalog

**Status:** ready-for-agent

- [ ] `xbabel-store` `load_config`: a configuration without `default_jitsi_base_url`, `work_default_calendar_id`, `personal_default_calendar_id` and `work_quiet_hours` loads, each field equal to `HubConfig::default()`.
- [ ] `xbabel-store` recovering load: a `config.toml` that does not parse is renamed to `config.toml.broken-<secs>`, the configuration from a valid `config.toml.bak` is returned, and the outcome names both paths.
- [ ] `xbabel-store` recovering load: when `config.toml.bak` does not parse either (or is missing), defaults are returned and the outcome says so; nothing is deleted.
- [ ] `HubController`: booted with a recovery outcome, the **Hub** holds one **StartNotice** in the active **InterfaceLanguage** that names the moved file; taking it once leaves none.
- [ ] Shell (`main.rs` start + `ui_stage.rs`): the start uses the recovering load instead of `expect("load hub config")`, and the shell status line shows the taken **StartNotice** (test drives the function the shell tick calls).
