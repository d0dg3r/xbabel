# 05: Avatars stay private

**What to build:** The avatar cache never falls back to a shared `/tmp` folder, and remote avatars are fetched only over https (audit B13). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/avatars.rs`, `crates/xbabel-mail/src/graph.rs`

**Status:** ready-for-agent

- [ ] `HubController` avatar cache fallback: with `XDG_RUNTIME_DIR` set it is `$XDG_RUNTIME_DIR/xbabel-avatars`; without it there is no fallback folder.
- [ ] `xbabel-mail` `fetch_remote_photo_bytes`: an `http://` URL returns an error before any request.

## Comments
