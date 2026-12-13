# 05: Avatars stay private

**What to build:** The avatar cache never falls back to a shared `/tmp` folder, and remote avatars are fetched only over https (audit B13). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/avatar_cache.rs`, `crates/xbabel-app/src/controller/avatars.rs`, `crates/xbabel-mail/src/graph.rs`

**Status:** ready-for-agent

- [ ] `xbabel-store` `AvatarCache::private_fallback`: with a runtime folder it is `<runtime>/xbabel-avatars`, 0700.
- [ ] `xbabel-store` `AvatarCache::private_fallback`: without one it is a new 0700 folder under the temp folder, never a planted `xbabel-avatars`.
- [ ] `xbabel-mail` `fetch_remote_photo_bytes`: an `http://` URL returns an error before any request.

## Comments
