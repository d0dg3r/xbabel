# Feature Spec: Today Wave 2 — RSS & News Feeds

**Status:** ready-for-agent

## Problem Statement

The **Today** section in the **Hub** currently covers the local day's **UnifiedEvent** agenda, active **Call** / **MeetingStage** hero slot, unread **Conversation**s, **Babelfish** **DraftProposal**s, and persisted **Quick Links**, but users still have to leave the **Hub** for a separate browser tab or feed reader to glance at their daily work and personal news briefings.

## Solution

Add a focused, non-blocking **NewsFeed** and **NewsItem** briefing pipeline to **Today** and **Settings** while keeping the ADR-0014 two-column Executive Briefing layout intact:

1. **Domain Model, Config & SQLite Cache:**
   - Persist subscribed **NewsFeed** definitions (URL, optional title, optional category, **Context**, enabled flag) in the **Hub** configuration so they are automatically included in a **HubBackup**.
   - Parse **RSS 2.0** and **Atom 1.0** feeds using the workspace XML parser, extracting title, link, publication timestamp, and a stripped plain-text excerpt, with conditional HTTP fetching (`ETag` / `Last-Modified`).
   - Store fetched **NewsItem**s, read state, and per-feed sync/error metadata in SQLite (outside **HubBackup**), retaining the newest 50 **NewsItem**s per **NewsFeed** while preserving read state across re-syncs.
2. **Today News Briefing Card:**
   - Render a compact Obsidian Craft **News** card in **Today**'s right column below **Quick Links** with **Context** filtering (`All` | `Work` | `Personal`), category filter pills (`All` + configured categories), an `Unread | All` toggle (defaulting to `Unread`), and a 15-item cap with expand/scroll.
   - Clicking a **NewsItem** opens its link in the system browser via the **Hub** URL opener and marks it read immediately; users can also toggle read state per row, click «Mark all read», or add a new **NewsFeed** inline via a compact `+` form (URL with `http`/`https` validation and automatic `https://`, optional title auto-filled on first fetch, optional category, inheriting the active **Context**).
   - Unread **NewsItem**s never inflate the chat unread counter in the **Today** header or icon rail.
3. **Settings NewsFeeds Area:**
   - Add a dedicated **NewsFeeds** section to the **Settings** studio sidebar (with a feed count badge) providing full management: add, edit (title, URL, category, **Context**), enable/disable toggle, delete, per-feed sync/error status display, and manual refresh.
4. **Non-Blocking Background Sync & Diagnostics:**
   - Refresh enabled **NewsFeed**s asynchronously on **Hub** startup, every 30 minutes, and on manual refresh from **Today** or **Settings**, notifying the UI on arrival without blocking rendering.
   - Isolate per-feed failures (timeout, HTTP error, malformed XML) so one broken **NewsFeed** never stalls others, surfacing the error in **Settings** and emitting a secret-free **DiagnosticEvent**.

## User Stories

1. As a **Hub** user, I want to subscribe to RSS 2.0 and Atom 1.0 **NewsFeed**s directly from **Today** using a compact `+` form, so that I can add a new source in seconds without leaving my daily briefing.
2. As a **Hub** user, I want newly added **NewsFeed**s to automatically prepend `https://` when I omit the scheme and reject non-`http`/`https` URLs, so that malformed links cannot break syncing.
3. As a **Hub** user, I want an untitled **NewsFeed** to automatically adopt the feed's `<title>` on its first successful fetch, so that I do not have to type titles manually.
4. As a **Hub** user, I want each **NewsFeed** to belong to a **Context** (`Work` or `Personal`), so that switching the global Topbar **Context** filter shows only relevant news alongside my calendar and chats.
5. As a **Hub** user, I want to assign an optional category to each **NewsFeed** and filter the **Today** news card with category pills (`All` + my categories), so that I can focus on one topic at a time.
6. As a **Hub** user, I want the **Today** news card to show unread **NewsItem**s by default with a quick `Unread | All` toggle, so that my briefing stays calm and actionable.
7. As a **Hub** user, I want each **NewsItem** row to display its title, source name, relative timestamp, and a compact one-line plain-text excerpt, so that I can scan headlines quickly without HTML clutter.
8. As a **Hub** user, I want clicking a **NewsItem** to open the article in my system browser and immediately mark it as read, so that I never re-read the same headline twice.
9. As a **Hub** user, I want to manually toggle a **NewsItem**'s read state or mark all visible **NewsItem**s as read in one click, so that I can clear my briefing quickly.
10. As a **Hub** user, I want unread **NewsItem**s to stay separate from my chat unread counters in the **Today** header and icon rail, so that news never looks like urgent messages.
11. As a **Hub** user, I want my **NewsItem** read state to persist across restarts and re-syncs while keeping SQLite bounded to the newest 50 items per **NewsFeed**, so that the database stays fast and small.
12. As a **Hub** user, I want a dedicated **NewsFeeds** area in **Settings** with a count badge, so that I can edit, categorize, enable/disable, or delete **NewsFeed**s and inspect their sync health in one place.
13. As a **Hub** user, I want my subscribed **NewsFeed** list to be included in a **HubBackup** while cached **NewsItem**s stay in local SQLite, so that restoring a backup restores my subscriptions without bloating the backup archive.
14. As a **Hub** user, I want **NewsFeed**s to refresh automatically on startup and every 30 minutes (plus via a manual refresh button) using `ETag` and `Last-Modified`, so that headlines stay fresh with minimal bandwidth and zero UI jank.
15. As a **Hub** user, I want a failing **NewsFeed** to record a clear error status in **Settings** and emit a **DiagnosticEvent** without blocking other **NewsFeed**s, so that one broken site never breaks my briefing.

## Implementation Decisions

- **Vocabulary:** Canonical terms **NewsFeed** and **NewsItem** are defined in `GLOSSARY.md` (distinct from **CalendarSource**).
- **XML & HTTP Layer:** Implement RSS 2.0 and Atom 1.0 parsing on top of the workspace's existing XML parser and HTTP client; strip HTML markup into a concise single-line plain-text excerpt and support conditional requests via `ETag` and `Last-Modified` (`304 Not Modified`).
- **Persistence Split:** Store **NewsFeed** definitions in the **Hub** TOML configuration (automatically covered by **HubBackup**). Store **NewsItem**s, read state, and per-feed fetch metadata (`etag`, `last_modified`, `last_fetched_at`, `last_error`) in dedicated SQLite tables (pruned to the newest 50 items per **NewsFeed** on sync, keyed by stable item identity so read flags survive re-syncs).
- **Today Layout & Limits:** Place the **News** card in **Today**'s right column below **Quick Links** inside the existing two-column Obsidian Craft layout. Default to `Unread` filter and cap the initial rendered list at 15 **NewsItem**s with an expand/show-more control.
- **Settings Studio Integration:** Add a dedicated `NewsFeeds` area to the **Settings** sidebar (with localized German CH / English labels and feed count badge) supporting full CRUD, enable/disable toggle, manual refresh, and per-feed error display.
- **Background Sync Isolation:** Run startup, 30-minute periodic, and manual **NewsFeed** syncs off the UI event loop; update the store and notify GPUI on completion; isolate per-feed errors and log a secret-free **DiagnosticEvent** on failure.

## Testing Decisions

- **Good tests assert external behaviour, not private internals:** Tests drive real XML payloads, SQLite persistence, and controller/UI seams without mocking away the core logic under test.
- **Store & Parser seam:** Verify RSS 2.0 and Atom 1.0 parsing (including HTML excerpt stripping and fallback IDs), `304 Not Modified` conditional handling, TOML/config round-trip (and **HubBackup** inclusion), 50-item pruning, and read-state persistence across re-syncs.
- **HubController seam:** Verify **Today** news view-model filtering (**Context**, category pills, `Unread | All`, 15-item cap), chat unread counter invariance, `UrlOpener` + mark-read on click, manual read toggle, mark-all-read, quick-add URL validation/normalization, **Settings** `NewsFeeds` CRUD, and isolated per-feed error status + **DiagnosticEvent** emission.
- **UI & Shell seam:** Verify the **Today** News card, **Settings** `NewsFeeds` page, and non-blocking background refresh trigger wire cleanly to the controller and respect localized **InterfaceLanguage** strings (`Deutsch CH` / `English`).

## Out of Scope

- Embedded HTML article reader inside the **Hub** (articles always open in the system browser).
- OPML import/export.
- Per-feed custom polling intervals or push notifications for **NewsItem**s.
- Babelfish AI summarization of **NewsItem**s (can follow in a later wave).

## Tickets

- [01: NewsFeed Config, RSS/Atom Parser & SQLite Store](issues/01-newsfeed-config-parser-and-sqlite-store.md)
- [02: Today News Briefing Card, Filters, Open & Read-State](issues/02-today-news-briefing-card-and-read-state.md)
- [03: Settings NewsFeeds Area (Full CRUD & Feed Health)](issues/03-settings-news-feeds-area.md)
- [04: Non-Blocking Startup & 30-Minute Background NewsFeed Sync](issues/04-background-news-feed-sync-and-diagnostics.md)
