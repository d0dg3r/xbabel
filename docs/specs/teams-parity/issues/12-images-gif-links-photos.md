# 12: Images, GIF send, link preview, profile photo

**What to build:** An inline image is a message part. A GIF send posts through chatsvc. A link preview is fetched for a bare URL. A **Direct** can supply a cached profile photo.

**Blocked by:** 01

**Touches:** `crates/xbabel-teams/src/org_chat.rs`, `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/chats.rs`

**Status:** done

- [x] Provider: an image in a message becomes an image part.
- [x] Provider: sending a GIF posts the GIF body.
- [x] Provider: a profile photo fetch is exposed as the conversation image.
