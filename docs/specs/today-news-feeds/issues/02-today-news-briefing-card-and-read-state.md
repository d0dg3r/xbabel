# 02: Today News Briefing Card, Filters, Open & Read-State

**What to build:** Add the compact Obsidian Craft **News** briefing card in **Today**'s right column (below **Quick Links**) with **Context** filtering (`All` | `Work` | `Personal`), category filter pills (`All` + configured categories), `Unread | All` toggle (default `Unread`), 15-item cap with expand/scroll, click-to-open via `XdgUrlOpener` + immediate mark-read, manual per-row read toggle, «Mark all read», and an inline `+` quick-add form — without changing the chat unread counter in the **Today** header or icon rail.

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/controller/today_news.rs`, `crates/xbabel-app/src/ui_calendar/today.rs`, `crates/xbabel-app/src/ui_calendar/today_news.rs`, `crates/xbabel-app/src/surface/mod.rs`

**Status:** ready-for-agent

- [ ] Hub-seam tests on `HubController` verify `today_news_section()` filters **NewsItem**s by active **Context**, category pill, and `Unread | All` toggle (defaulting to `Unread` and capping the initial page at 15 rows with expand support), while leaving `today_header().unread_total` and rail unread counts unchanged.
- [ ] Hub-seam tests on `HubController` verify clicking a **NewsItem** invokes `UrlOpener` and persists its read state in SQLite, manual read toggle flips read state, «Mark all read» marks visible items read, and inline `+` quick-add validates/normalizes the URL, assigns the active **Context** (`All` → `Work`), and persists the **NewsFeed** in `HubConfig`.
- [ ] `crates/xbabel-app/src/ui_calendar/today.rs` and `crates/xbabel-app/src/ui_calendar/today_news.rs` render the Obsidian Craft **News** card below **Quick Links** with localized `Deutsch CH` / `English` labels, category pills, `Unread | All` toggle, «Mark all read», refresh button, and inline `+` form wired to the controller methods.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
