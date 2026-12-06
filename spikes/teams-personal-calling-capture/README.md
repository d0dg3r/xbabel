# Spike — Teams Personal 1:1 calling capture

**PROTOTYPE. Throwaway. Not product code.** Excluded from the Cargo workspace via `spikes/*`.

## Question

During a real `teams.live.com` 1:1, do we observe call signalling, a calling Trouter, a TURN grant, and an MRI class (`8:live` vs `8:orgid`) that can feed the existing native `CallEngine` — without persisting secrets?

Research: [docs/research/teams-personal-1to1-calling-capture.md](../../docs/research/teams-personal-1to1-calling-capture.md). Grill: Call-first Wave 2, no MeetingStage Plan-B, Hub gate stays until this spike is green.

## Verdict

2026-12-03, port 9334. A new consumer account had to sign in to `teams.live.com` once before people search resolved it. After that, chat send worked, and a 1:1 produced call signalling. An org-linked chat stays blocked («Calling isn't available» / external organization).

| Check | Seen? |
| --- | --- |
| Signalling | yes. `api.flightproxy.skype.com` `/api/v2/cp/…conv.skype.com/conv/…` (`updateEndpointState`, `updateEndpointMetadata`, `leave`) and `/api/v2/cp/…cc.skype.com/cc/v1/incoming` plus `cc/v1/forked` (POST 200/202/204). Not Org's `teams.microsoft.com` `epconv` host |
| Trouter | yes. Websocket `go.trouter.teams.microsoft.com/v4/c`, registrar `POST teams.microsoft.com/registrar/prod/v2/registrations` (202) |
| TURN | yes. `GET edge.skype.com/trap/tokens` (200). Org's `teams.microsoft.com/trap/tokens` did not appear |
| MRI class | `8:live` and `8:orgid` on profile-picture URLs only. Call-thread MRI composition is not in this note |
| Audio + video negotiated | not proven. Chat header shows Audio call and Video call. An earlier Chromium log had an SDP payload-type collision |
| Hang-up | `POST …/conv/…/leave` returned 204 |

Native attach is not killed. Personal signalling is the Skype flightproxy conv/cc family, with consumer TURN on `edge.skype.com`, not a drop-in of the Org IC3 `epconv` URLs. Hub Wave-2 gate stays until a CallEngine probe uses these hosts without storing secrets.

### 2026-12-06 — ring while the Hub still shows Offline

Caller: Firefox on `teams.live.com` (joe@example.net), chat with the other Personal account. Callee capture: xbabel's headless Personal Chromium (`teams.live.com`, joe@example.org). The Firefox roster showed that account as Offline. The call still reached it.

| Step | Seen? |
| --- | --- |
| Create | `POST api.flightproxy.skype.com/api/v2/cpconv` → 201. Body keys: `callInvitation` (`callModalities: ["Audio"]`, `mediaContent.contentType: application/sdp-ngc-1.0`, SDP blob), `conversationRequest.applicationType: TFL`, `suppressDialout: false`, `participants.from` / `to` both `8:live`. Response `state.isMultiParty: false`, link keys include `leave`, `mute`, `updateEndpointState`. Caller UI: «Calling...». |
| Callee ring | This capture's own log: `cc/v1/forked/…/attach` (200) and `cc/v1/incoming/…/progress` (202), MRI class `8:live`. Tally: 176 interesting events, flag `epconv-or-flightproxy`. |
| Hang-up | Leave in Firefox. The call screen closed. |
| TURN | Not in this run's flags. The 2026-12-03 row still has `GET edge.skype.com/trap/tokens` (200). |

The Hub call button is still not this flow. An empty post is not `cpconv`, and the headless page's incoming `progress` never reaches the Hub UI.

## Run

Needs two consenting Personal accounts. Place the call in the browser that owns the debug port (xbabel's Personal Chromium, or a Chromium you start). This script never sends a call.

```bash
python3 spikes/teams-personal-calling-capture/capture.py --self-check
python3 spikes/teams-personal-calling-capture/capture.py --discover
python3 spikes/teams-personal-calling-capture/capture.py --port <devtools-port>
```

Then place, answer, and hang up a Personal 1:1. Ctrl-C prints MRI classes and flags.

Output `PROTOTYPE-capture.jsonl` is gitignored. It stores hosts, paths, query **keys**, header **names**, JSON key shape, and MRI class. It must not contain cookies, bearers, SkypeTokens, SDP, or ICE passwords. Delete it after you copy the sanitised verdict into this README.

## Out of scope

CallEngine attach probe (step 3 in the research note) starts only after this capture shows NGC-like signalling plus TURN. No Hub wiring. No `CallSignalling` researched mark.
