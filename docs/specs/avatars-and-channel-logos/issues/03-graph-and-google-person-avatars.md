# 03: Google & Graph People Contact Avatars

**What to build:** Populate `Person.image` from **Google People** and **Microsoft Graph** contact sources in `crates/xbabel-mail/src/`:
- In Google People sync (`crates/xbabel-mail/src/google.rs` or contacts parser), extract the primary non-default `photos[].url` into `Person.image` (ignoring default silhouette placeholders when `metadata.default == true`).
- In Microsoft Graph contacts/directory sync (`crates/xbabel-mail/src/graph.rs`), provide a photo-fetch helper (`contacts/{id}/photo/$value` / `users/{id}/photos/240x240/$value`) returning `Ok(None)` on `404` and caching bytes through `AvatarCache` so `Person.image` holds the local file path (zero auth headers leaked to UI).
- Ensure existing contact merge/dedup logic in `PersonMailIndex` preserves a non-empty `image` when merging records for the same **Person**.

**Blocked by:** 01

**Status:** ready-for-agent

**Touches:** `crates/xbabel-mail/src/google.rs`, `crates/xbabel-mail/src/graph.rs`, `crates/xbabel-core/src/person_mail.rs`

- [ ] Provider tests in `xbabel-mail` verify Google People `photos[].url` populates `Person.image` (skipping `default: true` placeholders) and Graph photo fetch returns `Ok(None)` on 404 and caches 200 bytes via `AvatarCache`.
- [ ] Unit tests in `xbabel-core` verify `PersonMailIndex` preserves `Person.image` across contact merges.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
