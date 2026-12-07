# 02: Teams Org Person Avatars & Team/Channel Logos

**What to build:** Extend `crates/xbabel-teams/src/org_chat/` so Teams Org can fetch raw image bytes + content-type for both **Person** avatars and Team/**Channel** logos through the authenticated Graph transport:
- Add `OrgPhotoBytes { bytes: Vec<u8>, content_type: String }` and `fetch_org_profile_photo_bytes(transport, user_id) -> Result<Option<OrgPhotoBytes>, ProviderError>` targeting `https://graph.microsoft.com/v1.0/users/{user_id}/photos/240x240/$value` (returning `Ok(None)` on HTTP `404`, `Err(...)` on transient/auth failures).
- Add `fetch_org_team_photo_bytes(transport, team_id) -> Result<Option<OrgPhotoBytes>, ProviderError>` targeting `https://graph.microsoft.com/v1.0/groups/{team_id}/photo/$value` (returning `Ok(None)` on HTTP `404`).
- Expose `load_profile_photo_into_cache` and `load_team_photo_into_cache` (or `AvatarCache`-backed helpers) on `TeamsOrgChatProvider` so `ConversationSummary.image` and `ChannelSummary.image` populate with the local cached file path (keeping existing `load_profile_photo` backwards-compatible if tests call it).

**Blocked by:** 01

**Status:** done

**Touches:** `crates/xbabel-teams/src/org_chat/mod.rs`, `crates/xbabel-teams/src/org_chat/org_photos.rs`, `crates/xbabel-teams/tests/org_photos.rs`, `crates/xbabel-teams/Cargo.toml`

- [x] Provider tests in `xbabel-teams` verify `fetch_org_profile_photo_bytes` and `fetch_org_team_photo_bytes` return `Ok(Some(bytes))` on 200 and `Ok(None)` on 404 without fabricating errors.
- [x] Provider tests verify `TeamsOrgChatProvider` caches fetched user and team photos in `AvatarCache`, marks 404s as negative hits, and exposes the cached file path on `ConversationSummary.image` and `ChannelSummary.image`.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
