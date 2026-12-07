# Feature Spec: Real Person Avatars & Team/Channel Logos (Wave 1)

**Status:** ready-for-agent

## Problem Statement

Across the **Hub**, **Person**s, **Conversation**s, Teams, and **Channel**s currently display only monogram circles even when the connected **Provider** exposes real profile photos and team logos. `crates/xbabel-teams` already contains `fetch_org_profile_photo` for Microsoft Graph user photos, but it is only exercised in a test and never wired into the live **Hub** sync, has no persistent local cache, no `404` negative caching, and no Team/Channel logo support. `Person` and `ChannelSummary` also lack an `image` field, and UI surfaces render separate ad-hoc monogram boxes.

## Solution

Introduce a unified, non-blocking, privacy-preserving **Avatar & Logo Pipeline** across the **Hub** (Wave 1 covering **Teams Org** and **Google/Graph People**; Matrix, Slack, Nextcloud Talk, and Teams Personal follow in Wave 2 on the same seam):

1. **Local XDG Disk Cache (`AvatarCache` in `xbabel-store`) & Domain Seams:**
   - Store downloaded PNG/JPEG/WebP files under `$XDG_CACHE_HOME/xbabel/avatars/` (explicitly outside `HubBackup` per ADR-0016, zero auth tokens persisted per ADR-0004/ADR-0018).
   - Enforce a **7-day positive TTL** and a **24-hour negative cache marker** for `404`/missing images so repeated syncs never hammer provider APIs.
   - Expose `#[serde(default)] pub image: Option<String>` consistently across `Person`, `ConversationSummary`, and `ChannelSummary`.
2. **Wave 1 Provider Fetchers:**
   - **Teams Org (`xbabel-teams`):** Fetch user profile photos (`users/{user_id}/photos/240x240/$value`) and Team/Channel logos (`groups/{team_id}/photo/$value`) through the authenticated Graph transport, distinguishing `404` (`Ok(None)`) from transient errors.
   - **Google / Graph People (`xbabel-mail`):** Populate `Person.image` from Google People `photos[].url` and Microsoft Graph contact/user photos, caching fetched image bytes locally through `AvatarCache`.
3. **Non-Blocking Background Loading in the Hub (`xbabel-app`):**
   - Immediately return cached local file paths (or `None` for instant monogram fallback) on startup and list render.
   - Fetch missing/expired photos asynchronously in the background, persist to `AvatarCache`, and refresh the GPUI view as images arrive.
4. **Shared Obsidian Craft Avatar/Logo Component:**
   - Render **Person** avatars as circles (`rounded_full()`) and Team/**Channel** logos as rounded squares / squircles (`rounded_md()` / `6px` radius) with `ObjectFit::Cover`, subtle hairline border, and automatic monogram fallback.
   - Wire consistently across all 5 Hub surfaces: **Chats & Groups**, **Channels**, **People**, **Today** (unread rows), and **Call Cockpit** (camera-off remote tiles & participant chips).

## Out of Scope (Wave 2)

- Matrix (`mxc://` thumbnails), Slack (`image_72` / team icons), Nextcloud Talk (OCS avatars), and Teams Personal avatar endpoints (will plug into the same `AvatarCache` and `image` seams in Wave 2).

## Tickets

- [01: XDG Avatar Disk Cache & Domain Image Seams](issues/01-avatar-disk-cache-and-domain-seams.md)
- [02: Teams Org Person Avatars & Team/Channel Logos](issues/02-teams-org-person-and-team-logo-fetch.md)
- [03: Google & Graph People Contact Avatars](issues/03-graph-and-google-person-avatars.md)
- [04: Non-Blocking Hub Background Avatar Loader & Controller Wiring](issues/04-hub-async-avatar-loader-and-controller-wiring.md)
- [05: Shared Obsidian Avatar/Logo Component Across All 5 Hub Surfaces](issues/05-shared-obsidian-avatar-component-across-hub.md)
