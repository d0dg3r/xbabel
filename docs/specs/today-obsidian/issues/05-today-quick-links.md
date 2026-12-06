# 05: Today Quick Links Panel & Config Persistence

**What to build:** Add a persisted **Quick Links** web-bookmark panel in the right column of **Today** (below Unread & Babelfish Drafts):
- **Persistence (`crates/xbabel-store/src/config.rs`):** Add `QuickLinkConfig { id: String, label: String, url: String, context: Option<ContextKind> }` and `#[serde(default)] pub quick_links: Vec<QuickLinkConfig>` to `HubConfig` so saved links survive restarts and older configs still load cleanly.
- **Controller (`crates/xbabel-app/src/controller/today.rs`):** Add `HubController` methods to list Quick Links filtered by the active `ContextFilter` (`All` / `Work` / `Personal`), add a link (trimming inputs, normalizing bare hostnames by prepending `https://`, rejecting empty or non-`http(s)` URLs, deriving a fallback label from the host if label is blank, persisting to `HubConfig`), remove a link by `id`, and resolve a link URL for opening.
- **UI (`crates/xbabel-app/src/ui_calendar.rs` & `crates/xbabel-app/src/main.rs`):** Render the Obsidian `#14181F` (`Panel`) Quick Links card with `LucideIcon::ExternalLink` header + `+` (`LucideIcon::Plus`) button toggling a compact inline add form (Label + URL + Save), `#191E27` (`Elevated`) link tiles/rows showing domain badge + label + `LucideIcon::ExternalLink` (click opens via `XdgUrlOpener::open_url`) + hover-revealed `LucideIcon::Close` remove icon, and a calm centered empty state when no links are saved yet.

**Blocked by:** 01, 04

**Status:** ready-for-agent

**Touches:** `crates/xbabel-store/src/config.rs`, `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/surface.rs`

- [ ] A unit test in `xbabel-store` verifies `HubConfig` round-trips `quick_links` and defaults cleanly when missing from legacy TOML/JSON config.
- [ ] Hub-seam tests verify adding (including `https://` normalization and rejecting invalid schemes), context filtering (`All` / `Work` / `Personal`), removing, and opening Quick Links on `HubController`.
- [ ] `crates/xbabel-app/src/ui_calendar.rs` and `crates/xbabel-app/src/main.rs` wire the Quick Links panel, inline add form, `XdgUrlOpener` click handler, and remove button.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
