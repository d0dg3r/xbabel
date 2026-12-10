# 02: Hub open starts every Teams Account at once; the first frame does not wait on Teams

**What to build:** When the **Hub** opens interactively, it begins the windowless **Session** of every Teams **Account** in the same call and returns at once, so the window builds and draws without waiting for Chromium. The **HubController** takes finished starts on the tick; only then is the **Session** recorded as live and the live Teams bridge, the live inbox and the Graph access token read start for that **Account**. While a start is pending, the Settings **Account** list shows «Teams startet…» (DE and EN) where it shows «aktiv ohne Fenster» today. A failed start shows today's notice. Closing the **Hub** stops pending starts' Chromium without waiting for their page target. The new start logic lives in a sibling of `session_lifecycle.rs`, which is at its line ceiling; the code matrix names it.

**Blocked by:** 01

**Status:** ready-for-agent

**Touches:** new `crates/xbabel-app/src/controller/teams_session_start.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/hub_tick.rs`, `crates/xbabel-app/src/controller/connect_copy.rs`, `crates/xbabel-app/src/ui_settings/studio.rs`, `docs/agents/code-matrix.md`

- [ ] `HubController` test: three Teams **Account**s with held readiness: `open_hub(Interactive)` returns, all three Chromium commands were spawned, and no **Session** is live yet.
- [ ] `HubController` test: releasing the **Account**s in a different order than they began makes each one live on the next tick, and the live Teams bridge was asked to connect for each (session attach: `note_live_session` runs on take, not on begin).
- [ ] `HubController` test: a pending **Account** reports «Teams startet…» through the controller method the Settings **Account** list calls, in DE and in EN; after take it reports «aktiv ohne Fenster».
- [ ] `HubController` test: a start whose child exited shows the same notice as today and leaves no live **Session**; the other **Account**s still go live.
- [ ] `HubController` test: closing the **Hub** with a pending start stops that Chromium without waiting for readiness.
- [ ] `ui_settings/studio.rs` shows «Teams startet…» by calling that controller method.
- [ ] `docs/agents/code-matrix.md` names `controller/teams_session_start.rs` for begin / pending / take of a Teams **Session** start.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
