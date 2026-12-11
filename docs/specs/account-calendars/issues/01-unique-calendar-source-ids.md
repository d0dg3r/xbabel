# 01: Unique CalendarSource ids

**What to build:** Give every new **CalendarSource** an id that no other **CalendarSource** in the config holds, and repair a config that already holds a duplicate id when it loads. Today `add_teams_account`, the CalDAV add and the Google add in `crates/xbabel-app/src/controller/settings.rs` build the id from `calendar_sources.len() + 1`, which repeats an id in use once an **Account** has been removed. The owner's config holds `src-teams-14` for both Teams **Account**s, so the **UnifiedEvent** «Test» of `teams:org:4` showed under the Personal calendar name and its Accept went to `teams:personal:4`. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-store/src/config.rs`

**Status:** ready-for-agent

- [ ] `HubController`: with a config whose **CalendarSource**s are `src-teams-2` and `src-caldav-1` (one removed before), adding a Teams **Account** creates a **CalendarSource** whose id differs from both.
- [ ] `HubController`: the same holds for the CalDAV add and the Google add.
- [ ] `xbabel-store` `load_config`: a config with two **CalendarSource**s that share one id loads with two different ids; the first keeps its id, and the config file is rewritten only if the Hub saves it.
- [ ] `HubController`: with the repaired config, an RSVP on a **UnifiedEvent** of the Teams Org **CalendarSource** goes to the Teams Org **Account**, not to the Teams Personal **Account**.

## Comments

- 2026-12-12: Found after the live test call. `hub.sqlite` holds «Test» (2026-12-11 23:00) once, source `["src-teams-14"]`, **Account** `["teams:org:4"]`, RSVP `Accepted`. The Personal **CalendarSource** has no **UnifiedEvent**. Account ids use the same `len() + 1` pattern (`teams:personal:4` and `teams:org:4`); there the `personal`/`org` part keeps them apart, but two Personal **Account**s could collide. Check that case while in the file.
