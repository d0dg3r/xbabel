# Feature Spec: Call Frame Budget

**Status:** ready-for-agent

Follows up the measurement in [teams-session-start-off-the-ui, ticket 06](../teams-session-start-off-the-ui/issues/06-rule-and-acceptance.md), which put drawing during a native **Call** out of that spec's scope. Uses the frame budget method of [review-follow-ups](../review-follow-ups/spec.md) (`docs/agents/frame-budget.md`). Reuses the fixture **Call** **Provider** of [readme-screenshots](../readme-screenshots/spec.md) as a load source.

## Problem Statement

During a native Teams Org **Call** on 2026-12-10 (dev profile) the **Hub** drew each frame in about 107 ms (p50) in Chats and Calls, against 5 ms outside a **Call**, and stopped responding for single gaps of 370 to 470 ms. The app feels stuck for as long as the **Call** runs.

The cause is not known. The code shows suspects, not proof:

- Every live Teams event, including every video picture (about 30 per second per stream), marks the whole **Hub** window for a repaint.
- Every incoming picture is turned into a new GPUI image and the old one is dropped, whether or not a tile shows it, for example while the user is in Chats.
- The picture bytes are copied on the UI side.
- Workspace crates run at `opt-level 0` in the dev profile.

`frame-budget.sh` can measure only without a **Call**: a real **Call** needs a second person, so no change can be checked again and again.

Teams Org, Teams Personal and Jitsi **Call**s all deliver pictures into the same `CallPictures` path, so all three are affected.

## Solution

First make the load reproducible: `frame-budget.sh --call` runs the **Hub** with a synthetic **Call** that delivers three camera streams at 1280×720 and 30 fps plus one screen share, through the same intake path a live **Call** uses. Then attribute the cost before fixing anything. Then fix what the attribution names, guided by four rules for video pictures:

1. Only the newest picture per stream counts.
2. A picture is converted and uploaded only when a tile draws it.
3. When no tile is visible (another **HubSection** without a picture-in-picture tile, or the **Hub** window hidden), pictures cause no repaint.
4. When a tile is visible, the **Hub** repaints at most once per frame, however many pictures arrive.

During a **Call** the **Hub** keeps the same budget as without one, in every **HubSection**: draw p95 at most 16 ms and no stall over 100 ms.

## User Stories

1. As a user in a **Call**, I want the **Hub** to react to clicks and typing as fast as without a **Call**, so that I can write in a **Conversation** while I talk.
2. As a user in a **Call**, I want to switch to Chats, Calendar or Today without the app freezing.
3. As a user in a **Call**, I want the video tiles to stay smooth while I watch them.
4. As a user whose **Hub** window is hidden in the tray during a **Call**, I want the **Hub** to spend nothing on pictures nobody sees.
5. As a user in a Jitsi or Teams Personal **Call**, I want the same smoothness as in a Teams Org **Call**.
6. As a developer, I want to measure the **Hub** under **Call** load with one command and no second person, so that I can prove a fix and catch a regression.
7. As a developer, I want the cost attributed before code changes, so that fixes target the real cause.
8. As a developer, I want the rules for when pictures repaint tested on the **Hub** seam, so that a later change cannot bring the cost back unnoticed.

## Implementation Decisions

- **Load source.** The synthetic **Call** builds on the fixture **Call** **Provider** of readme-screenshots (cargo feature `screenshot-fixtures`), which is described in the code as dev fixtures. It delivers its pictures through the same intake a live **Call** uses (the live event channel and `flush_call_pictures`), so the measurement sees the real path. Pictures are generated (a moving pattern), not loaded from files.
- **`frame-budget.sh --call`.** Builds with the feature, starts the synthetic **Call** and then walks every **HubSection** as today. Without `--call` the script behaves as before. The output format stays the same.
- **Attribution first.** As in review-follow-ups 02: `[DEBUG-…]` timings, leaving parts out, gdb stack samples. The result is quoted in the attribution ticket before a fix ticket starts. If it points at GPUI itself, work stops and is reported. A fix ticket whose suspect the attribution does not confirm is closed as `wontfix` with the reason.
- **Visibility decision on the Hub seam.** Whether pictures may repaint, and which streams are drawn, is decided by `HubController` state (current **HubSection**, cockpit and picture-in-picture state, window visible), not inside drawing code, so it is testable headless.
- **Newest picture wins.** Pending pictures stay keyed per stream; a picture that is replaced before it is drawn is never converted.
- **Repaint coalescing.** Picture arrivals mark a pending repaint; the **Hub** repaints at most once per frame. Other live Teams events keep their immediate repaint.
- **Conversion off the UI side** only if the attribution shows the copy or conversion as a cost.
- **Budget and profile.** Dev profile with `frame-budget.sh`, thresholds `FRAME_BUDGET_MS` 16 and `FRAME_STALL_MS` 100, as for every other measurement. One release build run is noted, without its own target.
- **No bisect.** The state before the **Call** rework is not measured; the synthetic load and the attribution replace that comparison.

## Testing Decisions

- Good tests check behaviour at the seam: given `HubController` state and incoming pictures, which streams are converted and whether a repaint is requested.
- `CallPictures` already has headless tests with `ImageDropHook`; new rules extend them (replaced pictures are not converted, hidden tiles convert nothing).
- `HubController` tests: in Chats without a picture-in-picture tile, incoming pictures request no repaint; with the cockpit visible, many pictures in one frame request one repaint; with the window hidden, nothing is converted; ending the **Call** clears everything as today.
- `frame-budget.sh --call` is the acceptance measurement; its output lines are quoted under `## Comments` in the tickets.
- Manual: one real Teams Org **Call** and one Jitsi **Call**, measured with `frame-budget.sh` while the **Call** runs.
- Prior art: `crates/xbabel-app/src/controller/tests/calls.rs`, `controller/chats/tests/call_media_2.rs`, `call_pictures.rs` tests, review-follow-ups 02.

## Out of Scope

- Video quality, resolution or frame rate negotiation with the remote side.
- Audio processing and **Call** media in the Teams or Jitsi runtimes beyond the picture handoff to the **Hub**.
- The **MeetingStage** (a browser window, not drawn by the **Hub**).
- Changing the dev profile's optimisation levels.
- Hover, typing and scrolling latency, which `frame-budget.sh` does not measure.

## Further Notes

- The FEATURES P2 line about the 107 ms frames points to this spec; its remark about the missing comparison with the state before the **Call** rework is dropped at close.
- Load on the machine shifts draw times many times over: compare only runs under similar load (`/proc/loadavg`), as `frame-budget.md` says.
