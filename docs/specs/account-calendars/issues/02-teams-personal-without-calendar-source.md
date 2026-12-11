# 02: Teams Personal Account without a CalendarSource

**What to build:** Stop treating a Teams Personal **Account** as a calendar. Adding one creates no Outlook/Teams **CalendarSource**, and an existing one in the config is removed (or skipped by the sync), so the notice «No live Graph token is active for Teams account …» no longer appears for it. See [spec](../spec.md).

**Blocked by:** None (shares `settings.rs` with 01, so it waits for 01 when both run).

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-store/src/config.rs`

**Status:** needs-triage

- [ ] `HubController`: adding a Teams Personal **Account** creates no **CalendarSource**.
- [ ] `HubController`: a config that holds an Outlook/Teams **CalendarSource** for a Teams Personal **Account** shows no Graph token notice for it after a sync.

## Comments

- 2026-12-12: The owner confirmed that the Teams app on the phone shows no calendar for the Personal **Account** (Microsoft account with an external address, owner@example.com). The Graph token reader (`crates/xbabel-teams/src/graph_token.js`) looks for a token with calendar scopes in the Teams page; the Personal page never holds one. Open question for triage: remove the **CalendarSource** from the config on load, or keep it and skip it in the sync. A Personal **Account** of someone whose Microsoft account does have an Outlook.com calendar would still get none; nothing reaches that calendar today either.
