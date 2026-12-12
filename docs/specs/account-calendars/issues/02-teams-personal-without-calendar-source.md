# 02: Teams Personal Account without a CalendarSource

**What to build:** Stop treating a Teams Personal **Account** as a calendar. Adding one creates no Outlook/Teams **CalendarSource**, and an existing one in the config is removed (or skipped by the sync), so the notice «No live Graph token is active for Teams account …» no longer appears for it. See [spec](../spec.md).

**Blocked by:** None (shares `settings.rs` with 01, so it waits for 01 when both run).

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-store/src/config.rs`

**Status:** ready-for-agent

- [ ] `HubController`: adding a Teams Personal **Account** creates no **CalendarSource**.
- [ ] `xbabel-store` `load_config`: an Outlook/Teams **CalendarSource** whose **Account** is a Teams Personal **Account** is dropped, and a Context default calendar id that named it is cleared. The file changes only when the Hub saves it.

## Comments

- 2026-12-12: The owner confirmed that the Teams app on the phone shows no calendar for the Personal **Account** (Microsoft account with an external address, owner@example.com). The Graph token reader (`crates/xbabel-teams/src/graph_token.js`) looks for a token with calendar scopes in the Teams page; the Personal page never holds one. Open question for triage: remove the **CalendarSource** from the config on load, or keep it and skip it in the sync. A Personal **Account** of someone whose Microsoft account does have an Outlook.com calendar would still get none; nothing reaches that calendar today either.
- 2026-12-12 (triage): Remove, not skip. A **CalendarSource** that can never deliver should vanish from Settings and the calendar sidebar, not stay as a dead toggle. Done in `load_config`, next to the duplicate-id repair of [01](01-unique-calendar-source-ids.md), so every start sees a clean config. The Personal Teams page never holds a calendar-scoped Graph token, whatever mailbox the Microsoft account has, so no Personal **Account** loses a working calendar.
