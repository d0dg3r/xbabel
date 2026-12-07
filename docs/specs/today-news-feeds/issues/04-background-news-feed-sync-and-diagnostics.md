# 04: Non-Blocking Startup & 30-Minute Background NewsFeed Sync

**What to build:** Wire automatic background **NewsFeed** syncing into the **Hub** shell on startup and every 30 minutes, plus manual refresh triggers from **Today** and **Settings**, using `ETag`/`Last-Modified` conditional requests, auto-populating untitled feeds from `<title>`, isolating per-feed failures into **Settings** health status + **DiagnosticEvent**, and refreshing the GPUI view via `cx.notify()` without blocking the UI loop.

**Blocked by:** 02, 03

**Touches:** `crates/xbabel-app/src/controller/today_news.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] Hub-seam tests on `HubController` verify syncing enabled **NewsFeed**s populates **NewsItem**s in SQLite, skips disabled feeds, auto-fills an empty feed title from the fetched `<title>`, preserves existing read state on re-sync, and isolates a failing feed by recording its error status and emitting a secret-free **DiagnosticEvent** while other feeds succeed.
- [ ] `crates/xbabel-app/src/main.rs` drives non-blocking **NewsFeed** sync on **Hub** startup, on a 30-minute periodic timer, and on manual refresh requests from **Today** and **Settings**, notifying GPUI (`cx.notify()`) when results arrive without blocking the UI event loop.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
