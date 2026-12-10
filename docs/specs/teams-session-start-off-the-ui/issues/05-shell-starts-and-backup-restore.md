# 05: Onboarding, Settings launch and backup restore begin the start through the Hub

**What to build:** The shell's Teams launch (onboarding and the Settings **Account** list) no longer starts the **Session** on the Teams **Session** manager directly; it calls the **HubController**'s begin and returns at once, and the existing «gestartet» notice shows when the start is taken. The **HubBackup** restore begins its headless starts the same way. With no caller left, the synchronous start in the Teams **Session** manager is removed (contract).

**Blocked by:** 04

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_stage.rs`, `crates/xbabel-app/src/controller/hub_backup.rs`, `crates/xbabel-app/src/controller/teams_session_start.rs`, `crates/xbabel-teams/src/session.rs`

- [ ] `HubController` test: the launch the shell calls returns with readiness held; after release and a tick the **Account** runs in the chosen mode and the notice reads as today.
- [ ] `HubController` test: a **HubBackup** restore with Teams **Account**s returns with readiness held; the **Account**s go live after take.
- [ ] `ui_stage.rs` calls the controller's begin and no longer calls the Teams **Session** manager's start.
- [ ] Provider: the Teams **Session** manager has no synchronous start left; every start goes through begin / take.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
