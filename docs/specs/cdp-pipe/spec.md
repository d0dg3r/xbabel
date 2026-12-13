# Feature Spec: CDP over a Pipe

**Status:** ready-for-agent

Wave 3 of the [audit 2026-12-13](../../audit/2026-12-13-fehler-luecken-plan.md), finding B1: the largest local hole before going public.

## Problem Statement

Every Teams **Session** and every **MeetingStage** starts Chromium with `--remote-debugging-port` on `127.0.0.1`. The DevTools port has no authentication. Any process of any user on the machine can read `/json/list` and call `Runtime.evaluate` in the signed-in Teams page: MSAL tokens, cookies, sending as the user. `pick_free_port` also has a race: the port is free when picked and may be taken before Chromium binds it.

## Solution

Chromium is started with `--remote-debugging-pipe`: it reads DevTools commands from file descriptor 3 and writes answers and events to file descriptor 4, both pipes held only by the **Hub**. No TCP port is opened, so no other process can reach DevTools. The **Hub** keeps one pipe connection per browser and talks to each page over a flattened target session.

## Tickets

- [01: A DevTools pipe in xbabel-core](issues/01-devtools-pipe-in-core.md) (`ready-for-agent`)
- [02: Teams Sessions and the MeetingStage start on the pipe](issues/02-browsers-start-on-the-pipe.md) (`ready-for-agent`)
- [03: The Teams Engine talks over the pipe](issues/03-engine-pipe-transport.md) (`ready-for-agent`)
- [04: No DevTools port in production code](issues/04-no-devtools-port.md) (`ready-for-agent`)

## User Stories

1. As a **Hub** user on a shared machine, I want no other process to reach my signed-in Teams page.
2. As a **Hub** user, I want Teams **Session**s and the **MeetingStage** to work as before.

## Implementation Decisions

- **Pipe** (`xbabel-core` `cdp_pipe`): `CdpPipe` owns the write end of Chromium's fd 3 and a reader for fd 4. Messages are JSON, each ended by a NUL byte. A reader worker hands each answer to the caller waiting on its `id`, and each event to the subscriber of its `sessionId`. When Chromium goes away, every waiting call fails and subscribers are dropped.
- **Spawn** (`xbabel-core` `OsProcessSpawner`): `ProcessCommand::devtools` names the pipe to set up. The spawner creates both pipes, and in the child copies them to fresh numbers before `dup2` onto 3 and 4: a `dup2` onto the same number keeps close-on-exec, and Chromium would start without its pipe. The pipe is registered under a `DevtoolsId`, a process-local number that replaces the port wherever the **Hub** passed one along; it is no TCP port and nothing outside the **Hub** can use it. Stopping the process unregisters it.
- **Same API, new transport** (`xbabel-core` `cdp`): `query_page_targets`, `wait_for_page_target`, `send_cdp_command`, `cdp_navigate` and `cdp_toggle_mute` keep their shape. Targets come from `Target.getTargets`; a target's address is `pipe://<id>/<targetId>`, and a command attaches with `Target.attachToTarget` (`flatten`), runs and detaches. Callers in `xbabel-teams` and `xbabel-stage` change only where they built the port.
- **Engine** (`xbabel-teams` `PipeTransport`): implements the Teams Engine's `session::Transport` with the engine's own `TabChannel`, which exists for transports that serve the commands themselves. `open` attaches to the app tab and pumps `TabCommand`s and events over the flattened session until both ends close, then detaches. No change in `vendor/teams-engine`.
- **No fallback**: no TCP opt-in. Developer probes that point at a browser the developer started (`CDP_ENDPOINT` examples, `TeamsLibrarySession::connect_cdp`) stay as tools; production code has no `--remote-debugging-port`, guarded by a guardrail.

## Testing Decisions

- Pipe: an in-process stand-in browser on two OS pipes checks framing, answers by `id`, errors, events by `sessionId` and the end of the browser.
- A real Chromium (the system one, or `/opt/pw-browsers/chromium`) started on the pipe lists its page, evaluates in it, navigates it and delivers events. Skipped when no Chromium is installed.
- Engine transport: the same real Chromium serves a `TabControl` call and a `TabEvent` through `PipeTransport`'s tab pump.
- The command builders: Teams and **MeetingStage** commands carry `--remote-debugging-pipe` and no port.

## Out of Scope

- A live Teams sign-in over the pipe: the owner checks it once after the merge (start a Teams Org and a Personal **Session**, chat, one **Call**).
- B2 **MeetingStage** partitions and the other wave 3 findings.
