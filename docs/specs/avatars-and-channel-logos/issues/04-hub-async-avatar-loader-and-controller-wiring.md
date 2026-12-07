# 04: Non-Blocking Hub Background Avatar Loader & Controller Wiring

**What to build:** Wire `AvatarCache` and non-blocking background fetching into `HubController` (`crates/xbabel-app/src/controller/`) and the GPUI shell (`crates/xbabel-app/src/main.rs`):
- Give `HubController` access to `AvatarCache` (backed by `$XDG_CACHE_HOME/xbabel/avatars/` in production and an isolated temp dir in tests).
- On list/view-model queries, immediately resolve cached local paths for:
  - **Chats & Groups** (`ChatRow.image` + message sender avatar + chat header avatar)
  - **Channels** (Team logo + `ChannelSummary.image`)
  - **People** (`Person.image`)
  - **Today** (`TodayUnreadRow.image`)
  - **Call Cockpit** (remote participant tile & chip `image`)
- Expose a deduplicated pending-avatar fetch queue on `HubController` (skipping cache hits and active 24h negative markers) driven asynchronously by the background shell loop in `crates/xbabel-app/src/main.rs`, writing results to `AvatarCache` and notifying GPUI (`cx.notify()`) on arrival so UI startup and scrolling never block.

**Blocked by:** 01, 02, 03

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/`, `crates/xbabel-app/src/main.rs`

- [ ] Hub-seam tests verify `HubController` serves cached local avatar/team-logo paths immediately across Chats, Channels, People, Today unread rows, and Call Cockpit tiles, and omits active 24h negative-cached keys from the pending fetch queue.
- [ ] Hub-seam tests verify completing a background avatar fetch stores the image in `AvatarCache` and makes the path visible on subsequent controller view-model queries.
- [ ] `crates/xbabel-app/src/main.rs` drives the background avatar fetch queue without blocking the UI event loop.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
