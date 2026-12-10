# Feature Spec: Teams Session Starts Leave the UI Side

**Status:** done. Six tickets under `issues/`: 01 → 02 → 03 → 04 → 05, and 06 after 02–05; all done. Measurements in [ticket 06](issues/06-rule-and-acceptance.md).

Follows [network-off-the-ui-callbacks](../network-off-the-ui-callbacks/spec.md). Its rule in `CODING_STANDARDS.md` («No waiting on the UI side») already forbids a synchronous DevTools call reached from a click handler or the tick. Starting a Teams **Session** is a case that spec missed: it waits on DevTools and sleeps in a polling loop on the UI side today.

## Problem Statement

Every time the **Hub** starts or restarts a Teams **Session**, the window stops responding until Chromium is up. The user sees it at three moments:

- **At start.** The **Hub** opens every Teams **Account**'s windowless **Session** while it builds the window, one **Account** after the other. The first frame waits for all of them.
- **When a Teams Org Call starts.** The **Hub** restarts that **Account**'s Chromium with a visible window, and the **Call** surface freezes meanwhile.
- **When that Call ends**, and when a **MeetingStage** borrows or returns a Teams window, the sign-in window opens, or the user opens Teams from Settings, Chats or onboarding. Each restarts Chromium on the UI side.

One start does two waits on the UI side:

| Wait | Where | Bound |
| --- | --- | --- |
| Earlier Chromium processes of this profile to exit after `SIGTERM` | `stop_orphaned_chromium` in the Teams **Session** manager | 2 s, polled every 50 ms |
| Chromium to report a DevTools page target | `wait_for_page_target` after spawning, with the manager's `startup_timeout` | 5 s in `main.rs`, polled every 80 ms |

Measured on 2026-12-10: a headless Chromium with an empty profile reports its page target after 0.3–0.5 s on the development machine. With a real Teams profile and the Teams URL it is likely longer (not measured). At start the waits add up per **Account**. When Chromium hangs without exiting, each start blocks for the full 5 s plus up to 2 s; a test that never started Chromium waited 3 × 5 s for exactly this reason (fixed in the test only, PR #58).

`scripts/dev/frame-budget.sh` did not catch the start: `open_hub(Interactive)` runs while the window is built, before the first frame, so there is no frame gap to measure.

## Solution

Starting a Teams **Session** never waits on the UI side. The **HubController** begins a start, the waiting runs in the background, and the **Hub** takes the finished start on a later tick, the begin / pending / take shape of [network-off-the-hub-tick](../network-off-the-hub-tick/spec.md). Spawning the Chromium process stays where it is; it returns in milliseconds. Clearing earlier processes of the profile and waiting for the page target move to the background.

At start, every Teams **Account**'s windowless **Session** begins at once, so the **Hub** shows its first frame without waiting for any of them, and the slowest **Account** sets the time until all are live, not the sum. While a **Session** starts, the **Hub** shows «Teams startet…» for that **Account** where it shows the **Session** state today. Everything that needs a live **Session** (the live Teams bridge, the live inbox, the Graph access token read) runs when the start is taken, not right after the call that began it.

## User Stories

1. As a user with Teams **Account**s, I want the **Hub** window to appear and respond right away at start, so that Teams starting in the background never delays the first frame.
2. As a user with several Teams **Account**s, I want their **Session**s to start side by side, so that the time until all are live is that of the slowest **Account**, not the sum.
3. As a user, I want to see «Teams startet…» for an **Account** whose **Session** is still starting, so that I know why its chats are not there yet.
4. As a user placing a Teams Org **Call**, I want the **Call** surface to stay responsive while Teams opens its window, so that I can still mute, hang up or look at the chat.
5. As a user ending a Teams Org **Call**, I want the **Hub** to stay responsive while Teams goes back to its windowless **Session**, so that the next click works at once.
6. As a user joining a Teams meeting in a **MeetingStage**, I want the **Hub** to stay responsive while the **MeetingStage** borrows the Teams window and gives it back, so that joining never freezes the window.
7. As a user signing in to Teams, I want the sign-in window to open without freezing the **Hub**, so that the **Hub** still reacts while Chromium comes up.
8. As a user opening Teams from Settings, Chats or onboarding, I want that click to return at once, so that the **Hub** does not hang on a slow Chromium.
9. As a user whose Chromium exits during start, I want the same notice as today for that **Account**, so that I learn the start failed.
10. As a user whose Chromium starts but reports no page within the timeout, I want the **Session** to count as started, as today, so that a slow page does not turn into an error.
11. As a user who starts and ends a Teams Org **Call** quickly, I want only the last start of that **Account** to count, so that a late result of an earlier start does not replace the **Session** I have now.
12. As a user who closes the **Hub** while a **Session** starts, I want the **Hub** to exit without waiting for that start, so that quitting stays immediate.
13. As a user, I want my Teams **Session** tokens and cookies to stay inside the Chromium profile, so that the zero-token rule holds (ADR-0004, ADR-0018).
14. As a developer, I want the time from process start to the first frame measured with real Teams **Account**s, so that I can prove the start no longer waits on Teams.
15. As a developer, I want `scripts/dev/frame-budget.sh` to report no gap over 100 ms while a Teams Org **Call** starts and ends, so that I can prove the **Call** path stays responsive.
16. As a developer, I want the rule in `CODING_STANDARDS.md` to name process starts and sleep-based polling, so that the next start path does not bring the freeze back.

## Implementation Decisions

- **Begin / pending / take for a Session start.** The Teams **Session** manager in `xbabel-teams` splits a start into a begin that acquires the profile lock, picks the port and spawns Chromium, and a background part that clears earlier processes of the profile first and then waits for the page target. Clearing earlier processes must finish before the spawn, so the begin hands the spawn to the background part as well when there are processes to clear; the begin itself never sleeps. The result of the background part is a pending start; the **HubController** takes finished starts on the tick and only then records the live **Session** (today's `note_live_session`) and starts what depends on it.
- **A readiness seam.** Waiting for the page target becomes replaceable in the Teams **Session** manager, the way its page reader already is. The real one polls DevTools as today; a test double holds the wait until the test releases it. The process spawner is already a seam (`ProcessSpawner`).
- **One start per Account.** A new begin for an **Account** first cancels that **Account**'s pending start in the Teams **Session** manager and stops its Chromium, so a stale start is never taken and a fast **Call** start and end cannot leave the earlier window behind. When the cancelled start may still clear or spawn on the profile, the new begin defers its spawn to its own background part, which waits for the cancelled one first; the begin itself never waits.
- **Same outcomes as today.** A Chromium that exits during the wait releases the profile lock and fails the start with today's notice. A page target that does not appear within `startup_timeout` while Chromium lives still counts as started. The timeout stays 5 s.
- **All Accounts at once at start.** The windowless start at Hub open begins every **Account**'s start in the same tick. `open_hub(Interactive)` no longer waits for any of them, so the window builds without Teams.
- **Every start path.** The paths that restart Chromium today all go through the begin: Hub open, sign-in window, restart after sign-in, Teams Org **Call** window and its restore, **MeetingStage** borrow and its restore, Teams window from Settings and from Chats, the onboarding and Settings launch in the shell, and the backup restore. A **Call** that needs the visible window keeps its current state machine; the window simply arrives on a later tick.
- **Shown state.** The **Hub** exposes «Teams startet…» per **Account** while a start is pending, through a connect phrase of the existing catalog (`settings_teams_starting`, German and English), shown where the **Session** state shows today.
- **Exit.** Closing the **Hub** stops pending starts' Chromium without waiting for their page target.
- **The rule.** `CODING_STANDARDS.md` «No waiting on the UI side» gains process starts that wait for readiness and sleep-based polling as named examples. No ADR, for the same reason as the spec this follows.

## Testing Decisions

- A good test drives the **HubController** the way the shell does and asserts what the user sees: whether the call returned, the «Teams startet…» state, the live **Session**, the notice. It never asserts on private fields or on the manager's internals.
- **Hub seam.** The **HubController** with a Teams **Session** manager built from `RecordingProcessSpawner` and the held readiness double. For each start path (Hub open, Teams Org **Call** window and restore, **MeetingStage** borrow and restore, sign-in window, Settings and Chats): the call returns while readiness is held; the **Account** shows «Teams startet…»; after release and a tick the **Session** is live and the live Teams bridge was asked to connect. Prior art: tests with `RecordingProcessSpawner` and `TeamsSessionManager::with_runtime` under `controller/session_lifecycle_tests/`, and the begin / pending / take tests in `controller/tests/teams_graph_tokens.rs`.
- **Several Accounts at Hub open.** Three **Account**s with held readiness: `open_hub(Interactive)` returns, all three were spawned, and each goes live when its own readiness is released, in any order.
- **Outcomes.** Readiness released with the child exited → the existing notice and no live **Session**. Readiness timing out with the child alive → live **Session**. Two begins for one **Account**, the first released last → only the second is live and the first child is stopped.
- **Provider seam in `xbabel-teams`.** The Teams **Session** manager's begin never calls the readiness double or sleeps; clearing earlier processes runs in the background part. Prior art: the existing manager tests in `xbabel-teams`.
- **Shell seam.** «Teams startet…» reaches `ui_*.rs` and `main.rs` through the controller method that returns the shown state (rule in `docs/agents/issue-tracker.md`). The onboarding and Settings launch in the shell call the controller's begin instead of starting the **Session** themselves.
- **Acceptance.** By hand, with real Teams Org and Teams Personal **Account**s: the time from process start to the first frame, before and after (method recorded in `docs/agents/frame-budget.md`); and `scripts/dev/frame-budget.sh` while a Teams Org **Call** starts and ends reports no gap over 100 ms. Both need real **Session**s, so they do not run in CI. Changed at acceptance (2026-12-10): a Teams Org **Call** placed from the **Hub** no longer restarts Chromium, so the frame budget was measured around a visible restart from Settings instead; the slow drawing during a native Org **Call** is a separate follow-up.

## Out of Scope

- Making Chromium itself start faster, or reusing a running Chromium across a visible/windowless switch instead of restarting it.
- Changing `startup_timeout` or the 2 s orphan wait.
- A mechanical guard against waits on the UI side; `CODING_STANDARDS.md` and review enforce the rule, as before.
- The **MeetingStage**'s own Chromium (`ChromiumStageController`), which has its own start path; a follow-up if it shows the same wait.

## Further Notes

- Found while measuring build and test times on 2026-12-10: the test `tokio_live_teams_bridge_forwards_org_realtime_events_to_hub_controller` took 15.2 s because it waited 3 × 5 s for a Chromium the recording spawner never starts. The test now passes `Duration::ZERO` (PR #58); the production path still waits.
- Suggested first ticket: all **Account**s begin at once at Hub open and the first frame no longer waits on Teams. It needs the readiness seam and begin / pending / take in the manager, which every later path reuses.
- Measured at acceptance (ticket 06): a real Teams profile reports its page target after 161–165 ms warm and 585–601 ms cold, 266 ms on a visible restart; the orphan wait took 17–24 ms when Chromium of a previous run was still alive and did not occur on a restart.
