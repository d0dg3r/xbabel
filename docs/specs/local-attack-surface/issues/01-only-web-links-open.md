# 01: Only web links open

**What to build:** `XdgUrlOpener` opens only `http` and `https` URLs; anything else is refused before a process starts (audit B6). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/platform.rs`

**Status:** ready-for-agent

- [ ] `xbabel-core` `XdgUrlOpener::open_url`: a `file://`, `smb://` or custom-scheme URL returns an error and starts nothing.
- [ ] `xbabel-core`: the scheme check accepts `http` and `https` in any letter case and nothing else.

## Comments
