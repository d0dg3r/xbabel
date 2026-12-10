# 03: A Teams Org Call opens and closes its Teams window without freezing the Hub

**What to build:** When a Teams Org **Call** needs the Teams client window, the **Hub** begins the visible restart of that **Account**'s Chromium and returns at once; the **Call** surface stays responsive and the window arrives on a later tick. When the **Call** ends, the return to the windowless **Session** works the same way. Each begin carries a per-**Account** sequence number: a taken start that is not the latest for its **Account** is dropped and its Chromium stopped, so starting and ending a **Call** quickly leaves no earlier window behind. The background restart is added beside the synchronous one (expand); only the **Call** window and its restore move to it here.

**Blocked by:** 02

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/teams_session_start.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`

- [x] `HubController` test: placing a Teams Org **Call** that shows the Teams client window returns with readiness held; the **Call** state is unchanged by the pending restart; after release and a tick the **Account** runs with a visible window.
- [x] `HubController` test: ending that **Call** with readiness held returns at once; after release and a tick the **Account** is back windowless.
- [x] `HubController` test: start and end a **Call** before either restart is released, then release the visible restart last: the **Account** ends windowless and the visible Chromium was stopped.
- [x] A Teams Personal **Call** still stays windowless and starts no restart (as today).
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

**Notes (done):** The background restart is `HubController::begin_teams_restart(account_id, mode, entry_url)` in `controller/teams_session_start.rs`, beside the synchronous `relaunch_teams` (expand). The **Call** window and its restore use it; the tick takes the restart like any start. No per-**Account** sequence number in the controller: `TeamsSessionManager::begin_session_start` stops the **Account**'s pending start first, so a stale start is never taken and its Chromium is stopped. The third test proves this at the Hub seam.
