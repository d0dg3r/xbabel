# 01: NewsFeed Config, RSS/Atom Parser & SQLite Store

**What to build:** Establish the **NewsFeed** and **NewsItem** domain types, persist subscribed **NewsFeed**s in the **Hub** configuration (covered by **HubBackup**), parse RSS 2.0 and Atom 1.0 feeds with plain-text excerpt extraction and `ETag`/`Last-Modified` conditional fetching, and store **NewsItem**s, read state, and per-feed sync state in SQLite with a 50-item-per-feed retention cap.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-core/src/lib.rs`, `crates/xbabel-store/src/config.rs`, `crates/xbabel-store/src/news.rs`, `crates/xbabel-store/src/sqlite_news.rs`, `crates/xbabel-store/src/sqlite.rs`

**Status:** ready-for-agent

- [ ] Library tests in `xbabel-store` verify `NewsFeedConfig` round-trips through `HubConfig` TOML (preserving URL, optional title, optional category, **Context**, enabled flag) with URL validation (`http`/`https` + automatic `https://` normalization) and is included in **HubBackup** while SQLite **NewsItem** rows stay outside **HubBackup**.
- [ ] Library tests in `xbabel-store` verify RSS 2.0 and Atom 1.0 XML parsing extracts feed `<title>`, item stable ID, title, link, publication timestamp, and stripped plain-text excerpt, and handles HTTP `304 Not Modified` via `ETag`/`Last-Modified`.
- [ ] Library tests in `xbabel-store` verify SQLite `news_items` and `news_feed_state` persist **NewsItem** read state across re-syncs, retain at most the newest 50 **NewsItem**s per **NewsFeed**, and delete a **NewsFeed**'s cached items when the feed is removed.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
