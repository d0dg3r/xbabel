# Feature Spec: Teams Org Call Surfaces

**Status:** ready-for-agent

Follow-up to [teams-engine-upstream-calls](../teams-engine-upstream-calls/spec.md). The engine already has the abilities; this cut builds the **Hub** surfaces.

## Problem Statement

A Teams Org **Call** in the **Hub** still hides abilities the engine already has. The user cannot put a 1:1 **Call** on **Hold**, so the live checklist item for hold and resume cannot be driven from the **Hub**. When this **Account** waits in a **Lobby**, the cockpit looks like a normal join. A refused «Zulassen» stays silent. A meeting that already requires **RecordingConsent** at join never asks, and the engine then refuses unmute and camera. After hangup there is no **CallReport**. A channel meeting join still sends no chat message id, so the engine falls back to the default meeting message.

The call dock today offers mute, camera, share, and hangup. The **Lobby** bar already admits one or all waiting **Participant**s. Live quality already shows as **CallHealth** in the cockpit header. Local **TranscriptConsent** is a different strip.

## Solution

The **Hub** grows five Teams Org surfaces on the existing **Call** cockpit and the **Calls** section:

- **Hold** on a connected 1:1 **Call**: dock button, local and remote state, resume only for a local **Hold**.
- **Lobby**: this **Account** waiting to enter, and a refused admit shown once.
- **RecordingConsent** strip, plus a running-recording hint. Mute and camera stay blocked until consent, as the engine already requires.
- **CallReport** after hangup, from audio samples collected during the **Call**.
- Channel meeting anchoring: the chat message id from the join URL, when the URL carries one.

Teams Personal, Jitsi, and SIP stay unchanged. The owner live-checks these surfaces after the implementation tickets; that check is not a gate for those tickets.

## Tickets

- [01: Hold on a connected 1:1 Call](issues/01-hold-on-a-connected-1-1-call.md) (`ready-for-agent`)
- [02: Lobby wait and refused admit](issues/02-lobby-wait-and-refused-admit.md) (`ready-for-agent`)
- [03: RecordingConsent and recording hint](issues/03-recording-consent-and-recording-hint.md) (`ready-for-agent`)
- [04: CallReport after hangup](issues/04-call-report-after-hangup.md) (`ready-for-agent`)
- [05: Channel meeting message id from the join URL](issues/05-channel-meeting-message-id-from-the-join-url.md) (`ready-for-agent`)
- [06: Owner live check of the new surfaces](issues/06-owner-live-check-of-the-new-surfaces.md) (`ready-for-human`)

## User Stories

**Hold**

1. As a user in a connected Teams Org 1:1 **Call**, I want a «Halten» / «Hold» button on the call dock, so that I can pause the **Call** without hanging up.
2. As a user in a Teams Org meeting **Call**, I want no **Hold** button, because a meeting is not on **Hold**.
3. As a user who placed a local **Hold**, I want the cockpit to say «Gehalten» / «On hold», so that I see why audio and video stopped.
4. As a user on local **Hold**, I want the same dock button to become «Fortsetzen» / «Resume», so that I can return to the **Call**.
5. As a user whose 1:1 **Call** the other side holds, I want the cockpit to say «Die Gegenseite hält» / «The other side is holding», so that I know why the **Call** went quiet.
6. As a user whose 1:1 **Call** the other side holds, I want no «Fortsetzen» from my side, because only the holder resumes.
7. As a user whose 1:1 **Call** the other side holds, I want to place my own **Hold** as well, so that both sides can pause.
8. As a user on **Hold**, I want mute, camera, and share to stay as the engine left them, so that **Hold** is not a second mute.
9. As a user who resumes a local **Hold**, I want camera and share to stay off until I turn them on, so that resume does not surprise the other side with a picture.
10. As a user whose **Hold** or resume fails, I want one cockpit line, so that I know the **Call** did not change.
11. As a user in a Teams Personal, Jitsi, or SIP **Call**, I want no Teams Org **Hold** button, so that those paths stay as they are.

**Lobby**

12. As a meeting organizer, I want the existing **Lobby** bar with «Zulassen» and «Alle zulassen», so that admit stays where it is.
13. As a user joining a Teams Org meeting that puts me in the **Lobby**, I want the cockpit to say I am waiting for a moderator, so that I do not think the join hung.
14. As a user waiting in the **Lobby**, I want to hang up, so that I can leave without being admitted.
15. As a user admitted from the **Lobby**, I want the normal **Call** surface, so that waiting ends when the meeting starts.
16. As a presenter whose «Zulassen» is refused, I want that refusal once on the **Lobby** bar, so that I know the person is still waiting.
17. As a presenter whose «Alle zulassen» is refused, I want that refusal once on the **Lobby** bar, so that a failed admit-all is not silent.
18. As a meeting organizer, I want no «Ablehnen» on the **Lobby** bar in this cut, so that admit stays the only **Lobby** action.

**RecordingConsent**

19. As a meeting participant, I want a **RecordingConsent** strip when the meeting already requires consent at join, so that I can agree before I speak.
20. As a meeting participant, I want the same strip when consent becomes required during the meeting, so that a late recording still asks.
21. As a meeting participant who has not given **RecordingConsent**, I want unmute and camera to stay blocked, so that the **Hub** matches the engine.
22. As a meeting participant, I want «Zustimmen» / «Agree» on the strip to give **RecordingConsent**, so that I can unmute and turn the camera on.
23. As a meeting participant whose consent send fails, I want one line, so that I can try again or hang up.
24. As a meeting participant who will not agree, I want hangup to stay available, so that I can leave without consenting.
25. As a meeting participant, I want a «Aufzeichnung» / «Recording» hint while the Teams cloud recording is running, so that I see that the meeting is being recorded.
26. As a meeting participant, I want no start or stop of the Teams cloud recording in this cut, so that the **Hub** only answers consent and shows the hint.
27. As a user in a **Call** that also asks for **TranscriptConsent**, I want both strips, **RecordingConsent** above **TranscriptConsent**, so that cloud recording and the local **Transcript** stay distinct.
28. As a user, I want **RecordingConsent** never to count as **TranscriptConsent**, so that agreeing to Teams recording does not open the remote side of a **Transcript**.

**CallReport**

29. As a user whose Teams Org **Call** collected audio samples, I want a **CallReport** card on **Calls** after hangup, so that I can see codec, bitrate, loss, and dropouts.
30. As a user, I want the live **CallHealth** indicator to stay the only quality display during the **Call**, so that the cockpit does not grow a second live panel.
31. As a user whose **Call** ended with no audio samples, I want no **CallReport** card, so that a short failed join does not show an empty report.
32. As a user, I want the **CallReport** to stay until the next **Call** or until I close it, so that I can read it after the cockpit closes.
33. As a user, I want the **CallReport** only in this **Hub** session, so that it never enters call history or a file on disk.
34. As a user of Teams Personal, Jitsi, or SIP, I want no Teams Org **CallReport**, so that those paths stay as they are.

**Channel meeting anchoring**

35. As a user joining a Teams Org meeting from a calendar event, **Today**, or a pasted link, I want the **Hub** to pass the chat message id when the join URL carries one, so that a channel meeting joins the message it is anchored to.
36. As a user whose join URL has no message id, or the id `0`, I want the join to keep today's fallback, so that ordinary meeting links still work.
37. As a user, I want no new join button on a **Channel** post in this cut, so that calendar, **Today**, and the pasted link stay the join paths.
38. As a user who joined a meeting by link, I want opening the **MeetingChat** in the cockpit to stay later work, so that this cut only anchors the engine join.

**Language, live check, and boundaries**

39. As a user with **InterfaceLanguage** German, I want every new label in Swiss spelling, so that the cockpit matches the rest of the **Hub**.
40. As a user with **InterfaceLanguage** English, I want every new label in English, so that the language switch covers these surfaces.
41. As the owner, I want a live check of **Hold**, self-**Lobby**, refused admit, **RecordingConsent**, **CallReport**, and a join URL with a message id, so that the surfaces are proven on a real Teams Org **Account**.
42. As a maintainer, I want that live check as an owner ticket, not as a gate for the implementation tickets, so that the surfaces can land before the owner is free to call.

## Implementation Decisions

- **Teams Org only.** Personal, Jitsi, and SIP **CallProvider**s ignore the new commands and events. A meeting **Call** never offers **Hold**.
- **Domain.** The shared **Call** command and event catalog gains **Hold** (on/off), **RecordingConsent**, hold state (active, local, remote), consent required, recording running, this **Account** waiting in the **Lobby**, and audio sample / end-of-call report material. `CallTarget::Meeting` gains an optional chat message id. Existing **Lobby** (waiting **Participant**s), Admit, AdmitAll, **CallHealth**, and **TranscriptConsent** stay.
- **Provider mapping.** The Teams Org **Provider** maps the new commands to the engine and maps engine hold, consent, recording, self-**Lobby**, audio samples, and the end report into **Hub** events. Join builds the meeting target with the message id from `CallTarget` or from the join URL. A missing id and the id `0` stay empty, and the engine keeps its default meeting message.
- **Join URL.** The engine join-URL parser today always drops the message id. This cut reads the path segment after the meeting conversation id when it is present and not `0`.
- **Hold surface.** The dock shows **Hold** only on a connected Teams Org 1:1 **Call**. Local **Hold** turns the button into Resume. Remote **Hold** shows the other-side line and does not offer Resume. Hold and resume failure notices show once in the cockpit. After resume, camera and share stay off until the user turns them on.
- **Lobby surface.** Self-wait reuses the Jitsi waiting pattern in the cockpit, with hangup. Admit failure notices (`admit_failed`, `admit_all_failed`) show once on the existing **Lobby** bar. Other engine notices stay silent, except consent failures and hold/resume failures named above. Deny stays unmapped.
- **RecordingConsent surface.** The strip sits under the cockpit toolbar, above the **TranscriptConsent** strip when both are open. Agree sends **RecordingConsent**. Consent failure and the engine «consent first» refusal show on that strip. The recording hint follows the engine recording-running event. Start and stop of cloud recording stay unmapped. There is no refuse-consent command.
- **CallReport surface.** During the **Call** the **Hub** keeps the latest audio sample fields (codec, bytes, loss, concealed samples). After hangup, **Calls** shows one card with codec, bitrate, loss, and dropouts. No samples: no card. Close or the next **Call** clears it. Nothing is written to SQLite or call history. **CallHealth** stays the live header indicator.
- **Frozen files.** New **Hub** behaviour goes to the sibling named for call placement, call media, cockpit media, and Teams Org call mapping. The type catalog stays the one domain module.
- **Notices.** The **Hub** today drops every call notice. This cut shows only the notice keys named above, in **InterfaceLanguage**, never the raw engine key.

## Testing Decisions

- A good test drives observable **Hub** or **Provider** behaviour: a command leaves the **Hub**, an event changes cockpit or **Calls** state, a join URL becomes a meeting target with or without a message id. It does not assert engine internals.
- Highest seams: **Hub** controller for dock/**Hold**, **Lobby** wait, consent strip, recording hint, and **CallReport**; Teams Org **Provider** mapping for commands, events, and meeting message id; cockpit and **Calls** UI wiring by the same source checks other `ui_*` tests use, because a visible control needs the shell to call the controller.
- Prior art: lobby admit controller and **Provider** tests; Jitsi wait UI; **TranscriptConsent** strip; **CallHealth** header; meeting-target mapping test that today expects no message id; fake Teams Org call transport.
- One red/green cycle per observable behaviour. **Hub**-named behaviour needs a **Hub** seam test.

## Out of Scope

- SIP hold, transfer, and park.
- Teams Personal and Jitsi **Hold**, **Lobby** wait, **RecordingConsent**, and **CallReport**.
- **Lobby** Deny.
- Starting or stopping Teams cloud recording, and a refuse-**RecordingConsent** command.
- The voice-quality measurement tool.
- A join button on a **Channel** post.
- Opening the **MeetingChat** of a meeting joined by link.
- The leftover engine live checklist from the upstream-calls spec (share orders, VPN, camera). That stays owner work outside this spec.
- Showing every engine call notice.

## Further Notes

- Glossary terms added with this cut: **Hold**, **Lobby**, **RecordingConsent**, **CallReport**.
- `call-end-and-signaling` stays a parallel spec. This cut builds on the finished **Lobby** admit bar.
- The owner closed the upstream-calls spec without its live checklist. This spec's owner ticket covers only the new surfaces.
- Tickets: [issues/](issues/).
