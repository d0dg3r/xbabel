# 02: Start at login writes the desktop autostart entry

**What to build:** Switching start at login on writes `xbabel.desktop` into the autostart folder, off removes it (C5). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/platform.rs`, `crates/xbabel-app/src/controller/startup.rs`, `crates/xbabel-app/src/main.rs`

**Status:** done

- [x] `xbabel-core`: the entry text with `Exec=`, write and remove in a given folder.
- [x] `HubController::set_hub_start_at_login`: writes or removes the entry when the **Hub** has an autostart folder.
- [x] `main.rs`: sets the folder from `$XDG_CONFIG_HOME` or `~/.config`.

## Comments

Done. `xbabel-core` `autostart` writes `xbabel.desktop` (path with a space quoted) and removes it; `set_hub_start_at_login` writes or removes it when the **Hub** has an autostart folder; `main.rs` calls `use_desktop_autostart` (folder from `$XDG_CONFIG_HOME` or `~/.config`, the current executable). Tests in `xbabel-core/tests/autostart.rs` and `claims_match_tests.rs`, RED against stubs. Not checked live: a login on the owner's desktop.
