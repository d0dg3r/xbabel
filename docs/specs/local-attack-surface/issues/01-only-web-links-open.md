# 01: Only web links open

**What to build:** `XdgUrlOpener` opens only `http` and `https` URLs; anything else is refused before a process starts (audit B6). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/platform.rs`

**Status:** done

- [x] `xbabel-core` `XdgUrlOpener::open_url`: a `file://`, `smb://` or custom-scheme URL returns an error and starts nothing.
- [x] `xbabel-core`: the scheme check accepts `http` and `https` in any letter case and nothing else.

## Comments

Done. `XdgUrlOpener::open_url` checks `is_web_link` before it spawns and answers `NOT_A_WEB_LINK`. RED: the refusal tests got the spawn error (no `xdg-open` in the container), so they compare the fixed message, which only the new check returns.
