# 03: Settings NewsFeeds Area (Full CRUD & Feed Health)

**What to build:** Add a dedicated **`NewsFeeds`** section to the **Settings** studio sidebar (with a feed count badge) where users can view all configured **NewsFeed**s, add new feeds, edit existing feeds (title, URL, category, **Context**), toggle enabled/disabled, delete feeds (cleaning up cached **NewsItem**s), inspect per-feed sync/error status, and trigger a manual refresh.

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-app/src/ui_settings/mod.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-app/src/ui_settings/news_feeds.rs`

**Status:** ready-for-agent

- [ ] Hub-seam tests on `HubController` verify `SettingsArea::NewsFeeds` appears in the **Settings** studio catalog with localized `Deutsch CH` / `English` labels and accurate feed count badge, without removing any existing **Settings** areas (`Accounts`, `Devices`, `Notifications`, `Startup`, `Sync`, `Hub`, `Babelfish`, `HubBackup`).
- [ ] Hub-seam tests on `HubController` verify full **NewsFeed** CRUD in **Settings** (add, edit title/URL/category/**Context**, enable/disable toggle, delete removing cached SQLite items) and expose each **NewsFeed**'s last sync timestamp and error status.
- [ ] `crates/xbabel-app/src/ui_settings/mod.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, and `crates/xbabel-app/src/ui_settings/news_feeds.rs` render the `NewsFeeds` sidebar entry and management page wired to the controller CRUD and manual refresh actions.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
