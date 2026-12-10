# 05: Onboarding, Settings launch and backup restore begin the start through the Hub

**What to build:** The shell's Teams launch (onboarding and the Settings **Account** list) no longer starts the **Session** on the Teams **Session** manager directly; it calls the **HubController**'s begin and returns at once, and the existing «gestartet» notice shows when the start is taken. The **HubBackup** restore begins its headless starts the same way. With no caller left, the synchronous start in the Teams **Session** manager is removed (contract).

**Blocked by:** 04

**Status:** done

**Touches:** `crates/xbabel-app/src/ui_stage.rs`, `crates/xbabel-app/src/controller/hub_backup.rs`, `crates/xbabel-app/src/controller/teams_session_start.rs`, `crates/xbabel-teams/src/session.rs`

- [x] `HubController` test: the launch the shell calls returns with readiness held; after release and a tick the **Account** runs in the chosen mode and the notice reads as today.
- [x] `HubController` test: a **HubBackup** restore with Teams **Account**s returns with readiness held; the **Account**s go live after take.
- [x] `ui_stage.rs` calls the controller's begin and no longer calls the Teams **Session** manager's start.
- [x] Provider: the Teams **Session** manager has no synchronous start left; every start goes through begin / take.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
- [x] Review follow-up: the **HubBackup** restore stops every running **Session** and every pending start before a profile is replaced (`restoring_a_hub_backup_stops_pending_teams_starts_before_replacing_profiles`). A cancelled deferred start can still spawn after cancellation (between its last check and the spawn), so while one has not settled the restore refuses at once, keeps the import waiting and begins the paused **Account**s again — no waiting on the UI side (`restoring_a_hub_backup_waits_while_a_stopped_teams_start_may_still_spawn_on_its_profile`).
