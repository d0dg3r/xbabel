# 01: XDG Avatar Disk Cache & Domain Image Seams

**What to build:**
- Add `AvatarCache` in `crates/xbabel-store/src/avatar_cache.rs` (re-exported from `crates/xbabel-store/src/lib.rs`) storing cached image files under `$XDG_CACHE_HOME/xbabel/avatars/` (or a test-injected directory):
  - Deterministic hashed filename per logical key (`account_id` + entity kind + entity ID) with safe extension (`png`, `jpg`, `webp`).
  - **7-day positive TTL**: `lookup(key, now)` returns `AvatarLookup::Hit(PathBuf)` while fresh, `AvatarLookup::Miss` when absent or expired.
  - **24-hour negative cache**: `mark_missing(key, now)` writes a `.missing` marker so `lookup(key, now)` returns `AvatarLookup::NegativeHit` for 24 hours; `clear_missing(key)` allows manual refresh to retry immediately.
  - `store(key, bytes, content_type, now)` writes the image atomically, removes any `.missing` marker, and returns the cached `PathBuf`.
- Extend `Person` (`crates/xbabel-core/src/person_mail.rs`) and `ChannelSummary` (`crates/xbabel-core/src/domain.rs`) with `#[serde(default)] pub image: Option<String>` matching `ConversationSummary`.

**Blocked by:** none

**Status:** ready-for-agent

**Touches:** `crates/xbabel-store/src/avatar_cache.rs`, `crates/xbabel-store/src/lib.rs`, `crates/xbabel-core/src/person_mail.rs`, `crates/xbabel-core/src/domain.rs`

- [ ] Unit tests in `xbabel-store` verify `AvatarCache` positive hit/expiry (7-day TTL), 24-hour negative `404` marker hit/expiry, `clear_missing`, and atomic store clearing a previous negative marker.
- [ ] Unit tests in `xbabel-core` verify `Person` and `ChannelSummary` serde round-trip with `image: Some(...)` and default to `None` when omitted.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
