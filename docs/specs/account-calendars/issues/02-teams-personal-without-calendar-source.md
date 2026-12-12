# 02: Teams Personal Account without a CalendarSource

**What to build:** Stop treating a Teams Personal **Account** as a calendar. Adding one creates no Outlook/Teams **CalendarSource**, and an existing one in the config is removed (or skipped by the sync), so the notice «No live Graph token is active for Teams account …» no longer appears for it. See [spec](../spec.md).

**Blocked by:** None (shares `settings.rs` with 01, so it waits for 01 when both run).

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-store/src/config.rs`

**Status:** done

- [x] `HubController`: adding a Teams Personal **Account** creates no **CalendarSource**.
- [x] `xbabel-store` `load_config`: an Outlook/Teams **CalendarSource** whose **Account** is a Teams Personal **Account** is dropped, and a Context default calendar id that named it is cleared. The file changes only when the Hub saves it.

## Comments

- 2026-12-12: The owner confirmed that the Teams app on the phone shows no calendar for the Personal **Account** (Microsoft account with an external address, owner@example.com). The Graph token reader (`crates/xbabel-teams/src/graph_token.js`) looks for a token with calendar scopes in the Teams page; the Personal page never holds one. Open question for triage: remove the **CalendarSource** from the config on load, or keep it and skip it in the sync. A Personal **Account** of someone whose Microsoft account does have an Outlook.com calendar would still get none; nothing reaches that calendar today either.
- 2026-12-12 (triage): Remove, not skip. A **CalendarSource** that can never deliver should vanish from Settings and the calendar sidebar, not stay as a dead toggle. Done in `load_config`, next to the duplicate-id repair of [01](01-unique-calendar-source-ids.md), so every start sees a clean config. The Personal Teams page never holds a calendar-scoped Graph token, whatever mailbox the Microsoft account has, so no Personal **Account** loses a working calendar.
- 2026-12-12: Done. `add_teams_account` pushes the Outlook/Teams **CalendarSource** only for a Teams Org **Account**. `load_config` drops every Outlook/Teams **CalendarSource** whose **Account** has the provider `TeamsPersonal` and clears a Context default calendar that named a dropped source, unless a kept source of that Context still holds the id. The drop runs before the duplicate-id repair of [01](01-unique-calendar-source-ids.md): in the owner's config both sources carried `src-teams-14`, so the Org source now keeps `src-teams-14`, the id its stored **UnifiedEvent**s («Test») already name, instead of getting a fresh one. Tests: `controller::settings_accounts::tests::teams_personal_calendar::adding_a_teams_personal_account_creates_no_calendar_source` and, in `crates/xbabel-store/tests/teams_personal_calendar.rs`, `the_calendar_source_of_a_teams_personal_account_is_dropped_on_load`, `a_context_default_calendar_that_named_the_dropped_source_is_cleared_on_load`, `the_org_calendar_source_keeps_the_id_the_dropped_personal_source_shared` (RED with the repair running first: the Org source got `src-teams-3`), `a_work_default_calendar_that_names_the_shared_id_stays_on_the_org_source`, and `loading_a_config_with_a_teams_personal_calendar_source_leaves_the_file_as_it_was` (green on arrival: `load_config` never writes). `accounts::disconnecting_stops_the_teams_session_and_clears_its_default_calendar` seeded its kept Personal default from a Teams Personal calendar; it now keeps a Teams Org **Account** in the Personal Context.
