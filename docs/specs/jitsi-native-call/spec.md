# Feature Spec: Jitsi Meeting as a Native Call

**Status:** ready-for-agent

## Problem Statement

A Jitsi meeting opens in the **MeetingStage** today. There it is a second Chromium window outside the **Call** model: it uses its own devices instead of the saved call devices, it has its own mute that the **Hub**'s hotkeys and tray do not reach, and the **Hub** sees no **Participant**s and no **MeetingChat**. Teams and SIP **Call**s already share one cockpit, so a Jitsi meeting is the odd one out. A self-hosted Jitsi link that is not on `meet.jit.si` or a `jitsi.*` host is not even recognised as Jitsi.

## Solution

The **Hub** joins a Jitsi meeting natively as a **Call**, as decided in [ADR-0031](../../adr/0031-jitsi-meeting-as-native-call.md). The join happens as a guest by link: no **Account**, no sign-in, microphone on, camera off, and the display name from the profile. The meeting shows in the same cockpit as Teams and SIP, with the saved call devices, mute, hang-up, the **Participant** list, the dominant speaker, the remote video and the **MeetingChat**.

When the native join is not possible, the **Hub** opens the same meeting in the **MeetingStage** with a short notice and never leaves the user outside the meeting. That covers a lobby, an E2EE room, a server that refuses the client, or a link that is not Jitsi after all. A meeting that is waiting for its host is different: there the **Hub** waits. A password-protected room asks for the password in the **Hub**. A setting «Jitsi immer in der MeetingStage öffnen» (off by default) skips the native path completely.

A meeting can be joined from the existing Smart-Join on a **UnifiedEvent** and from a new field in Calls where a meeting link is pasted.

The protocol path was proven by the throwaway spike `spikes/jitsi-native/` on branch `prototype/jitsi-native`. It covered guest join on docker-jitsi-meet and meet.jit.si, audio both ways, remote 720p video, **MeetingChat**, password rooms, and the refusal signals listed below.

## User Stories

### Starting the Call

1. As a **Hub** user, I want «Beitreten» on a **UnifiedEvent** with a Jitsi link to start a native **Call**, so that the meeting runs in the same cockpit as my Teams and SIP **Call**s.
2. As a **Hub** user, I want to paste a meeting link into a field in Calls and join it, so that I can join a meeting that is not in my calendar.
3. As a **Hub** user, I want a pasted link on a self-hosted Jitsi server to be recognised even when its host name is not `meet.jit.si` or `jitsi.*`, so that company instances work.
4. As a **Hub** user, I want a pasted link that turns out not to be Jitsi to open in the **MeetingStage**, so that pasting never fails silently.
5. As a **Hub** user, I want to join with my microphone on and my camera off, so that I am heard at once and do not show video by surprise.
6. As a **Hub** user, I want the other **Participant**s to see my profile display name, so that they know who joined.
7. As a **Hub** user, I want the saved microphone and speaker (ADR-0029) to be used on join, so that I don't pick devices again for Jitsi.
8. As a **Hub** user, I want a Jitsi **Call** to obey the one-live-**Call** rule like any other **Call**, so that joining a meeting during a SIP **Call** behaves the same as joining a Teams meeting.

### In the Call

9. As a **Hub** user, I want to mute and unmute from the cockpit, the hotkey and the tray, so that Jitsi behaves like every other **Call**.
10. As a remote **Participant**, I want to see the **Hub** user's mute state in my Jitsi client, so that I know whether they can hear me speak.
11. As a **Hub** user, I want to see the list of **Participant**s with their display names, joining and leaving live, so that I know who is in the meeting.
12. As a **Hub** user, I want each **Participant**'s mute state and camera state shown, so that I know who can be heard and seen.
13. As a **Hub** user, I want the dominant speaker marked, so that I see who is talking.
14. As a **Hub** user, I want to see the remote cameras in the cockpit's video tiles, so that a Jitsi meeting looks like a Teams meeting.
15. As a **Hub** user, I want remote audio to play on my saved speaker, so that I hear everyone.
16. As a **Hub** user, I want to change microphone or speaker during the **Call**, so that I can switch to a headset.
17. As a **Hub** user, I want to see reactions others send (shown, not sent), so that I don't miss a raised hand or applause.
18. As a **Hub** user, I want to hang up and leave the meeting cleanly, so that the others see me leave at once.
19. As a **Hub** user, I want the **Call** to end in the **Hub** when the server ends my session, so that the cockpit never shows a dead **Call**.

### MeetingChat

20. As a **Hub** user, I want the meeting's chat to appear as a **MeetingChat** while the **Call** runs, so that I can read what is written in the meeting.
21. As a **Hub** user, I want to send a message into the **MeetingChat** from the **Hub**, so that I can take part without leaving the cockpit.
22. As a **Hub** user, I want each **MeetingChat** message to show the sender's display name, so that I know who wrote it.
23. As a **Hub** user, I want the **MeetingChat** to open from the cockpit, so that I don't search the chat lists during a meeting.

### When native is not possible

24. As a **Hub** user, I want a lobby room to open in the **MeetingStage** with a notice, so that I can knock there and still get in.
25. As a **Hub** user, I want an E2EE meeting to open in the **MeetingStage** with a notice, so that I never sit in a meeting that only plays noise.
26. As a **Hub** user, I want a meeting that the server refuses for my client to open in the **MeetingStage** with a notice, so that a Jitsi server update never locks me out.
27. As a **Hub** user, I want a meeting whose host has not arrived yet to show «Warten auf Gastgeber» and join by itself once the host is there, so that I am not sent to the **MeetingStage** just for being early.
28. As a **Hub** user, I want to be asked for the password of a locked room in the **Hub**, and to join natively after entering it, so that password rooms stay native.
29. As a **Hub** user, I want a wrong password to ask again, without falling back, so that a typo does not cost me the native **Call**.
30. As a **Hub** user, I want a meeting that needs a sign-in on its server to open in the **MeetingStage**, so that I can sign in there.
31. As a **Hub** user, I want any other join failure to open the **MeetingStage** with a notice rather than a dead error, so that I always reach the meeting.
32. As a **Hub** user, I want the notice to say in one short line why the meeting opened in the **MeetingStage**, so that I understand what happened.

### Setting

33. As a **Hub** user, I want a setting «Jitsi immer in der MeetingStage öffnen» (off by default), so that I can bypass the native path if a Jitsi release breaks it without a refusal the **Hub** can detect.
34. As a **Hub** user, I want that setting to apply to both Smart-Join and the pasted link, so that it means what it says.

## Implementation Decisions

- **A new Provider crate, `xbabel-jitsi`,** implements `CallProvider` on the workspace `libwebrtc` (ADR-0031). It contains the XMPP-over-WebSocket transport (RFC 7395, SASL ANONYMOUS, resource bind), the Jicofo conference request, the MUC, the Jingle answerer, the Jingle↔SDP translation, and the SCTP bridge channel. The spike shows that its own WebSocket framing on `tokio-tungstenite` is small, so no XMPP crate is needed.
- **Discovering the deployment.** From the meeting URL, the Provider reads the deployment's `config.js` (`hosts.domain`, `hosts.anonymousdomain`, `hosts.muc`, `hosts.focus`, `websocket`, `bridgeChannel.preferSctp`) and derives the room from the URL path. A URL whose origin serves no Jitsi `config.js` is reported as «not Jitsi». That is what lets a pasted link on any host be recognised (story 3) without widening `detect_meeting_platform`.
- **Required capabilities**, advertised by the Provider in disco#info, following the spike and the LJM set:
  - Jingle, RTP, ICE-UDP, DTLS and DTLS-SCTP
  - audio and video
  - RTX, TCC and REMB
  - `source-name` and `receive-multiple-video-streams`
  - `json-encoded-sources`, without which Jicofo offers no SCTP
  - `ssrc-rewriting-1`
  - `visitors-1`, `start-muted-room-metadata` and `client-requirements-1`

  Not advertised: `rtp-mid-demux` and E2EE.
- **Endpoint id.** The MUC resource is the first 8 characters of the server-assigned JID username, which meet.jit.si enforces.
- **Unified Plan explode.** Each remote source gets its own recv m-line, and mids are never reused; a removed source rejects its m-line. Sources come from Jingle `source-add`/`source-remove` (JSON-encoded, expanded as LJM `expandSourcesFromJson` does) or, with SSRC rewriting, from the bridge's `AudioSourcesMap`/`VideoSourcesMap`. Both paths renegotiate locally only. Local sources are named `<endpoint>-a0` / `<endpoint>-v0`, and the mute state goes out in the `SourceInfo` presence.
- **P2P is declined.** A `session-initiate` from a non-focus **Participant** is answered with `session-terminate` / `decline`. Media always runs through the JVB.
- **Receive video.** Our presence carries `jitsi_participant_codecList` (VP8 first, then the others the decoder supports). The bridge channel sends `ReceiverVideoConstraints` sized to the cockpit tiles. The first version sends no camera (stories 5 and 14).
- **Refusal classification**, a pure function in `xbabel-jitsi` from the stanzas the spike captured:

  | Signal | Outcome |
  |---|---|
  | MUC presence error `auth` / `not-authorized` | `PasswordRequired` |
  | `registration-required` + `<lobbyroom>` | `Lobby` |
  | `registration-required` + `<waiting-for-host/>` | `WaitingForHost` |
  | IQ `<client-requirements action="reject">` with a hard `missing-feature` | `ClientRefused`, carrying the feature names |
  | Conference-request error `not-authorized` or a property `authentication=true` | `SignInRequired` |
  | A `vnode` (visitor redirect) | `Unsupported` |
  | A **Participant** presence with `jitsi_participant_e2ee.enabled=true` or feature `https://jitsi.org/meet/e2ee` | `E2ee`. This one is presence-driven, because the server does not refuse. |
  | Not Jitsi, transport failure, or a session-terminate before media | `Unavailable` |
- **Hub reaction to a refusal.** The Provider reports refusals as a `CallEvent`.
  - `PasswordRequired` asks for the password and retries natively.
  - `WaitingForHost` shows the waiting state and retries.
  - Every other refusal ends the native **Call** and opens the **MeetingStage** for the same URL through `open_stage_in_context`, with a one-line notice that names the reason. This mirrors the Teams Org path, where `join_meeting` returning `Unsupported` falls back to the **MeetingStage**.
- **Implicit Hub account.** The **Hub** registers one Jitsi `CallProvider` under a reserved, Hub-owned `AccountId` at boot. No onboarding is needed, and it is not shown in **Settings** or in the **Account** list. A JWT **Account** can be added beside it later.
- **Entry points on `HubController`:**
  - `join_event_meeting` gains a Jitsi branch next to Teams Org: when the link is Jitsi and the setting is off, it calls `CallProvider::join_meeting` on the Jitsi provider; otherwise it uses the **MeetingStage** as today.
  - A new pasted-link join takes a URL. It routes Teams Org links as `join_event_meeting` does, tries Jitsi natively for every other `http(s)` link (unless the setting is on), and opens the **MeetingStage** for the rest and for «not Jitsi».
  - `route_meeting` stays as it is for the **MeetingStage** decision.
- **Runtime.** The Provider's async work runs on the app's existing Tokio runtime, whose handle is passed in as for `TokioLiveTeamsBridge`. The `CallProvider` side is synchronous over mpsc command/event channels, the same shape as `TeamsOrgLiveCallProvider` and `spawn_org_call_bridge`.
- **Devices.** The Provider handles `CallCommand::SelectInput`, `SelectOutput`, `SetMicSettings`, `RefreshDevices`, `SetMuted` and `Hangup`, and emits `CallEvent::Devices`, `Muted` and `Media`. The saved devices then apply through `apply_saved_hub_call_devices_once` with no Jitsi-specific code.
- **Participants and dominant speaker.**
  - **Participant**s come from MUC presence (nick, `SourceInfo` mute and video state), mapped onto the cockpit's existing **Participant** rows.
  - The dominant speaker is new for the **Hub**. It comes from the bridge's `DominantSpeakerEndpointChangeEvent` and is carried on the **Call** as one optional **Participant** marker, which any **Provider** may fill later.
- **Reactions** come from bridge `EndpointMessage`s with `name: "reactions"`, a jitsi-meet convention. They are shown on the cockpit only and never sent.
- **MeetingChat.** The room's groupchat is one **Conversation** of kind **MeetingChat** on the implicit Jitsi account, for the length of the **Call**. It lists under Groups as other **MeetingChat**s do, and the cockpit opens it. Messages are MUC `groupchat` bodies with the sender's nick, sending included. It is not persisted after the **Call**.
- **Setting.** A new boolean `HubConfig` field, «Jitsi immer in der MeetingStage öffnen», defaults to off. It has a getter and setter pair on `HubController` (pattern: `hub_mirror_self_view`) and bilingual labels from the Hub catalog.
- **Zero-token rule.** A guest join needs no token. Nothing from the Jitsi session is written to disk.

## Testing Decisions

- Good tests check external behaviour only: what the **Hub** shows and routes, and what the Provider reports for a given server conversation. They do not check internal state of the translator or the transport.
- **Hub seam (A).** Headless `HubController` tests with a fake Jitsi `CallProvider` attached under the reserved account and a `FakeStage`. They cover:
  - Smart-Join and the pasted link start a native **Call**.
  - The setting forces the **MeetingStage**.
  - Each fallback refusal opens the **MeetingStage** with its notice and leaves no live **Call**.
  - `PasswordRequired` and `WaitingForHost` keep the **Call** native.
  - Mute, hang-up, **Participant** rows, the dominant speaker and the **MeetingChat** follow the Provider's events.
  - The saved devices are applied once.

  Prior art: `controller/tests/stage.rs` (`joining_work_teams_meeting_opens_org_call_not_meeting_stage`, `join_event_meeting_surfaces_stage_error_and_keeps_stage_inactive`), `controller/tests/calls_2.rs` and `hub_call_devices_tests/saved_2.rs`.
- **Provider seam (B).** `xbabel-jitsi` tests drive the Provider against a scriptable XMPP peer that replays the stanzas captured in the spike. They cover:
  - the join sequence (login, conference request, MUC, `session-initiate`, `session-accept` shape including source names and caps);
  - the refusal classification for every row of the table;
  - JSON-source expansion;
  - Jingle↔SDP as pure functions (offer explode, `source-add`/`source-remove`, source-map add, answer to `session-accept`);
  - `MeetingChat` in and out;
  - P2P decline.

  Prior art: the scripted transports in `crates/xbabel-teams/tests/org_call.rs`.
- **Media interop** (DTLS, ICE, decode) is covered by one ignored live test against a local docker-jitsi-meet and a headless browser **Participant**, as in the spike. It is not part of the quality gate.

## Out of Scope

- Sending our own camera, simulcast, and screen sharing (the next step after this spec)
- E2EE, lobby knocking and breakout rooms. These stay in the **MeetingStage**, per ADR-0031.
- Sign-in, JWT **Account**s, and creating rooms on meet.jit.si
- Visitor mode (vnode redirect), which falls back
- Sending reactions, polls, file sharing and recording control
- Persisting **MeetingChat** history after the **Call**
- Moderator actions (kick, mute others, lock the room)

## Further Notes

- The spike's README holds the exact refusal stanzas, the server versions tested, and how to re-run: `spikes/jitsi-native/README.md` on `prototype/jitsi-native`.
- Jitsi gives no compatibility promise. The setting covers a server change that breaks the native path without a detectable refusal. `ClientRefused` carries the missing feature names, so a **DiagnosticEvent** can record them.
- The spike tested docker-jitsi-meet `unstable` of 2026-12-07 (jicofo `1.0-1244`, JVB `2.3-378`) and meet.jit.si on 2026-12-08.

## Tickets

- [01: Jitsi Provider joins as a guest with audio both ways](issues/01-provider-guest-join-audio.md)
- [02: Smart-Join starts a native Jitsi Call](issues/02-smart-join-native-call.md)
- [03: Fallback to the MeetingStage with a notice](issues/03-fallback-meeting-stage.md)
- [04: Password prompt and waiting for the host](issues/04-password-and-waiting-for-host.md)
- [05: Paste a meeting link in Calls](issues/05-paste-meeting-link.md)
- [06: Setting «Jitsi immer in der MeetingStage öffnen»](issues/06-always-meeting-stage-setting.md)
- [07: Participants, remote video and the dominant speaker](issues/07-participants-video-dominant-speaker.md)
- [08: MeetingChat in the cockpit](issues/08-meeting-chat.md)
- [09: Show reactions](issues/09-show-reactions.md)
