# Feature Spec: Call End and Signaling

**Status:** ready-for-agent

Wave 1 of the [audit 2026-12-13](../../audit/2026-12-13-fehler-luecken-plan.md) (findings A9–A12, A16, A17).

## Problem Statement

A **Call** must always be possible to end. Today it is not:

1. The Teams Org bridge drops `Hangup` and `EndMeeting` without a word when it no longer holds an active **Call**. Meanwhile the **Hub** has already set the **Call** to ended on its own side (audit A9a). The live test on 2026-12-11 stopped here: after the web client joined and left, hanging up did nothing.
2. `hangup_call` and `reject_call` return the **Provider** error before they end the **Call** locally, and every view drops that result. A failed hangup leaves the **Call** visibly live, with no message (audit A10).
3. SIGTERM ends the process without hanging up, and the headless Teams Chromium stays behind (audit A11). The tray «Beenden» already hangs up first.
4. A person waiting in the lobby shows as an ordinary chip, and the **Hub** cannot admit anyone. A meeting joined by link says «No chat Conversation for this Call» (audit A12).
5. A Jitsi join can hang in «Connecting» forever: neither the WebSocket nor the XMPP login has a time limit (audit A16).
6. `EndMeeting` is not real: the live **Provider** turns it into a local hangup (audit A17).

## Solution

- The bridge answers a `Hangup`/`EndMeeting` without an active **Call** with an ended state event, so the **Hub** and the bridge agree.
- `hangup_call` and `reject_call` always end the **Call** locally. A **Provider** error is still returned and queued as a notice the shell shows in the status line, whichever view hung up.
- SIGTERM takes the same quit path as the tray: hang up, give the hangup its ticks, then quit. A clean quit ends the Teams sessions in order.
- `EndMeeting` reaches the engine as `EndMeeting`.
- The Jitsi WebSocket open and the XMPP login each get a time limit; past it the join is refused as unavailable.
- The lobby flag of a **Participant** reaches the **Hub**: the chip says so, and the **Hub** offers «Zulassen» for one and «Alle zulassen».
- Re-registering a running **Call** when the Teams endpoint changes (audit A9b) needs the owner's live test and is cut as its own ticket.

## Tickets

- [01: The bridge ends a hangup without an active Call](issues/01-bridge-ends-a-hangup-without-a-call.md) (`ready-for-agent`)
- [02: Hangup and reject always end the Call locally](issues/02-hangup-always-ends-the-call-locally.md) (`ready-for-agent`)
- [03: EndMeeting reaches the engine](issues/03-end-meeting-reaches-the-engine.md) (`ready-for-agent`)
- [04: A Jitsi join times out](issues/04-jitsi-join-times-out.md) (`ready-for-agent`)
- [05: SIGTERM quits like the tray](issues/05-sigterm-quits-like-the-tray.md) (`ready-for-agent`)
- [06: Lobby on the chip, admit from the Hub](issues/06-lobby-and-admit.md) (`ready-for-agent`)
- [07: Re-register running Calls on a new endpoint](issues/07-reregister-calls-on-a-new-endpoint.md) (`ready-for-human`)

## User Stories

1. As a **Call** participant, I want «Auflegen» to end the **Call** in the **Hub** every time, so that I am never stuck in a **Call** that looks live.
2. As a **Call** participant, I want to see why a hangup failed, so that I know the other side may still see me.
3. As a **Call** participant, I want the **Hub** and the Teams bridge to agree that a **Call** ended, so that the next **Call** starts clean.
4. As a meeting organizer, I want «Meeting beenden» to end the meeting for everyone when the engine supports it.
5. As a Jitsi user, I want a join that cannot connect to fail within seconds, so that I can try again or use the browser.
6. As a **Hub** user, I want a system shutdown (SIGTERM) to hang up my **Call** first, so that the other side does not keep a dead **Call**.
7. As a **Hub** user, I want a SIGTERM to leave no Teams Chromium running behind a clean quit.
8. As a meeting organizer, I want to see who waits in the lobby and admit one or all of them from the **Hub**.

## Implementation Decisions

- **Local end first** (`xbabel-app`): `hangup_call`/`reject_call` call the **Provider**, then end the **Call** locally whatever the answer, then return the **Provider** error. A stuck **Call** is worse than a possibly late end on the other side. The audit's «set Ended only on the event» is dropped in favour of this. The bridge's ended event (ticket 01) arrives later and finds the **Call** already ended, which is harmless.
- **Bridge** (`xbabel-teams` `spawn_org_call_bridge`): in the catch-all command arm, a `Hangup`/`EndMeeting` with `active_call == None` sends `CallEvent::State(CallState::Ended)`.
- **EndMeeting** (`TeamsOrgLiveCallProvider`): `EndMeeting` is sent as `CallCommand::EndMeeting`, and local state is cleared as for a hangup. The page-bridge `TeamsOrgLibraryCall` has no end-for-all signalling and keeps its hangup. The engine already ends for all in a meeting and falls back to leaving otherwise.
- **Quit** (`xbabel-app`): the tray «Beenden» body becomes `HubController::request_quit`. A SIGTERM handler only sets a flag. The shell tick takes the flag and calls `request_quit`. No parent-death signal for Chromium: `PR_SET_PDEATHSIG` fires when the spawning OS task ends, not the process, and each Teams session spawns Chromium from its own worker task. A killed **Hub** still leaves Chromium behind; that half of audit A11 stays open.
- **Jitsi** (`xbabel-jitsi` `meeting::run`): one `tokio::time::timeout` around `transport.open` and `login` together, `JitsiJoinOptions::connect_timeout` (15 s in the **Hub**). A timeout is the existing `MeetingRefusal::Unavailable`.
- **Lobby** (`xbabel-core`, `xbabel-teams`, `xbabel-app`): **Participant** chips carry `in_lobby` from the engine roster. `CallCommand::Admit { participant_id }` and `CallCommand::AdmitAll` map to the engine commands. The cockpit chip shows «Wartet» / «Waiting» and offers «Zulassen» / «Admit». The roster widget offers «Alle zulassen» / «Admit all» while someone waits.

## Testing Decisions

- Bridge: the existing fake engine in `crates/xbabel-teams/tests/org_call.rs`.
- **Hub**: `HubController` tests with a **Call** **Provider** whose `hangup`/`reject` fail; UI wiring by source checks as in other `ui_*` tests.
- Jitsi: a transport stand-in whose `open` never resolves, and one whose login is never answered, with a short `connect_timeout`.
- Quit: `request_quit` with an active **Call** hangs up before the process end is due; the signal flag drives the same path.

## Out of Scope

- The 18 s process end after the tray quit (owner measurement first).
- `call-frame-budget` tickets 06 and 09 (owner measurement).
- The Personal **Call** «Call dialing 00:00» (audit A14).
- Resolving the **MeetingChat** of a meeting joined by link (audit A12, second half): it needs the meeting's chat id from the join flow and a live check, and moves to a later wave.
