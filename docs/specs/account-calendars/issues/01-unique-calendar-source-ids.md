# 01: Unique CalendarSource ids

**What to build:** Give every new **CalendarSource** an id that no other **CalendarSource** in the config holds, and repair a config that already holds a duplicate id when it loads. Today `add_teams_account`, the CalDAV add and the Google add in `crates/xbabel-app/src/controller/settings.rs` build the id from `calendar_sources.len() + 1`, which repeats an id in use once an **Account** has been removed. The owner's config holds `src-teams-14` for both Teams **Account**s, so the **UnifiedEvent** «Test» of `teams:org:4` showed under the Personal calendar name and its Accept went to `teams:personal:4`. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-store/src/config.rs`, `crates/xbabel-store/src/lib.rs`

**Status:** done

- [x] `HubController`: with a config whose **CalendarSource**s are `src-caldav-2` and `src-teams-3` (source 1 removed before), adding a Teams **Account** creates a **CalendarSource** whose id differs from both.
- [x] `HubController`: the same holds for the CalDAV add, the Google add and the ICS feed add.
- [x] `xbabel-store` `load_config`: a config with two **CalendarSource**s that share one id loads with two different ids; the first keeps its id, and the config file is rewritten only if the Hub saves it.
- [x] `HubController`: with the repaired config, an RSVP on a **UnifiedEvent** of the Teams Org **CalendarSource** goes to the Teams Org **Account**, not to the Teams Personal **Account**.

## Comments

- 2026-12-12: Found after the live test call. `hub.sqlite` holds «Test» (2026-12-11 23:00) once, source `["src-teams-14"]`, **Account** `["teams:org:4"]`, RSVP `Accepted`. The Personal **CalendarSource** has no **UnifiedEvent**. Account ids use the same `len() + 1` pattern (`teams:personal:4` and `teams:org:4`); there the `personal`/`org` part keeps them apart, but two Personal **Account**s could collide. Check that case while in the file.
- 2026-12-12: Done. `xbabel_store::unused_calendar_source_id` hands out the first free `<prefix>-<n>` from `len() + 1` upward; the Teams, CalDAV, Google and ICS adds use it, and `load_config` gives a repeated id a free one (the first keeps it). Tests: `controller::settings_accounts::tests::source_ids::*` (four adds, each RED with the duplicate id first, and the RSVP case) and `config_and_secrets::a_config_whose_calendar_sources_share_an_id_loads_with_the_second_one_renamed`. The RSVP test was green on arrival because the repair already existed; with the repair switched off it failed with the owner's symptom (`["teams:personal:4 Kalender"]` instead of `["teams:org:4 Kalender"]`), then the repair was restored.
- 2026-12-12: In the owner's config the Personal source keeps `src-teams-14` and the Org source gets a new id. Events already stored with `src-teams-14` still point at the Personal source until the next sync of the Org source rewrites their `source_ids` (the upsert replaces them by event id). Account ids and the other source kinds (mail, CardDAV, Matrix, Slack, Talk, plugins, SIP) keep the `len() + 1` pattern: see [04](04-unique-account-and-source-ids.md).
