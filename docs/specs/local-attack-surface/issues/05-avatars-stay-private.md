# 05: Avatars stay private

**What to build:** The avatar cache never falls back to a shared `/tmp` folder, and remote avatars are fetched only over https (audit B13). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/avatar_cache.rs`, `crates/xbabel-app/src/controller/avatars.rs`, `crates/xbabel-mail/src/graph.rs`

**Status:** done

- [x] `xbabel-store` `AvatarCache::private_fallback`: with a runtime folder it is `<runtime>/xbabel-avatars`, 0700.
- [x] `xbabel-store` `AvatarCache::private_fallback`: without one it is a new 0700 folder under the temp folder, never a planted `xbabel-avatars`.
- [x] `xbabel-mail` `fetch_remote_photo_bytes`: an `http://` URL returns an error before any request.

## Comments

Done. `AvatarCache::private_fallback` (runtime folder, else a freshly created 0700 folder); `default_avatar_cache` reads `XDG_RUNTIME_DIR`. `fetch_remote_photo_bytes` refuses non-https with `REMOTE_PHOTO_NEEDS_HTTPS`. Tests in `crates/xbabel-store/tests/private_files.rs` and `graph.rs`, RED against the stubs.
