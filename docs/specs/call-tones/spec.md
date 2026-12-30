# Feature Spec: Call Tones

**Status:** done (2026-12-10: ticket 04, the last open one, passed the headset check). Decision: [ADR-0035](../../adr/0035-the-hub-plays-call-tones.md).

## Problem Statement

Every **Call** is silent. A user who places a **Call** hears nothing while the other side rings, so they cannot tell whether the **Call** is going through. When the other side declines or is busy, nothing tells them; the **Call** surface just closes. When a connected **Call** ends, whoever hung up, there is no sound either, so on a headset the user often only notices the end by looking at the screen.

The incoming **Ringtone** is silent too. [telephony-live ticket 02](../telephony-live/issues/02-ringtone-gate.md) is marked done, but the **Hub** only computes the tone and never plays it. The only sound for an incoming **Call** is the sound hint on the desktop notification, and many desktops ignore it.

## Solution

The **Hub** plays the **Ringtone** and every **CallTone** itself, on the speaker the **Call** uses, the same way for every **Account**:

- While the other side rings, the user hears a ringback (425 Hz, 1 s on, 4 s off).
- When the other side declines, is busy, does not answer, or cannot be reached, or the **Call** fails before it connects, the user hears a busy tone (425 Hz, 0.5 s on, 0.5 s off, three cycles).
- When a connected **Call** ends, whoever hung up, the user hears an end tone (three short 425 Hz pips).
- While an incoming **Call** rings, the user hears the **Ringtone**, unless the **Hub** notification sound is off or **QuietHours** apply.

When the network plays its own ringback, the **Hub** stays quiet so the user never hears two at once.

## User Stories

1. As a user placing a Teams Org 1:1 **Call**, I want to hear a ringback while the other side rings, so that I know the **Call** is going through.
2. As a user placing a **Call**, I want the ringback to stop the moment the other side answers, so that I hear their first word.
3. As a user placing a **Call**, I want no ringback while the **Call** is still being set up and the other side does not ring yet, so that the ringback means what it says.
4. As a user placing a **Call** where the network's own ringback actually reaches my speaker, I want the **Hub** to stay quiet, so that I never hear two tones at once. A network ringback that is only announced and never plays does not count.
5. As a user whose **Call** is declined, I want to hear a busy tone, so that I know without looking that nobody will answer.
6. As a user whose **Call** reaches someone who is busy or cannot be reached, or fails before it connects, I want to hear the busy tone, so that I can try again later.
7. As a user whose **Call** rings out unanswered, I want to hear the busy tone, so that I know the **Call** has ended.
8. As a user who cancels my own outgoing **Call** before it connects, I want silence, so that the **Hub** does not answer my own action with noise.
9. As a user in a connected **Call**, I want to hear an end tone when the other side hangs up, so that I notice on a headset that I am alone.
10. As a user in a connected **Call**, I want to hear the end tone when I hang up, so that I know the hang-up worked.
11. As a user whose connected **Call** drops because of a media error, I want to hear the end tone, so that a dropped **Call** does not leave me talking to nobody.
12. As a user leaving a Teams Org meeting, I want to hear the end tone, because a meeting is a **Call** too.
13. As a user joining a Teams Org meeting, I want no ringback, because nobody rings in a meeting.
14. As a user being called, I want to hear the **Ringtone** on my saved speaker while the **Call** rings, so that I notice the **Call** without watching the screen.
15. As a user who turned the **Hub** notification sound off, I want the **Ringtone** to stay silent, so that the switch keeps meaning what it says.
16. As a user inside **QuietHours**, I want the **Ringtone** to stay silent, so that **QuietHours** keep working.
17. As a user inside **QuietHours** who places a **Call** myself, I want ringback, busy tone, and end tone anyway, because a **CallTone** reports on a **Call** I chose to be in and is not a notification.
18. As a user with the **Hub** notification sound off, I still want every **CallTone**, for the same reason.
19. As a user who misses, declines, or answers elsewhere an incoming **Call**, I want the **Ringtone** to stop and no other tone to follow, so that a missed **Call** stays quiet.
20. As a user with a headset saved in **HubCallDevices**, I want every tone in that headset, including the ringback before the **Call** connects, so that tones do not come out of the laptop speaker.
21. As a user who switched the speaker during a **Call**, I want the end tone on the speaker I switched to, so that it reaches the device I am wearing.
22. As a user placing a Teams Personal 1:1 **Call**, I want the same ringback, busy tone, and end tone as for Teams Org, so that a **Call** sounds the same whatever **Account** carries it.
23. As a user placing a Teams Personal 1:1 **Call**, I want the **Hub** to stay quiet if the Teams page already plays its own ringback, so that I never hear two at once.
24. As a user whose Teams Org **Call** is briefly reconnecting, I want no tone, so that a short network blip does not sound like the end of the **Call**.
25. As a user who starts a new **Call** while a busy tone or end tone from the last one is still playing, I want that tone to stop at once, so that tones from two **Calls** never overlap.
26. As a user running a **DeviceCheck**, I want no **CallTone** to start during it, because a **DeviceCheck** is not a **Call**.

## Implementation Decisions

- **One deep module decides which sound plays.** A **Hub**-side call-sound model takes the **Call**'s events (state, outgoing progress, end kind, whether the **Call** was ever connected, whether the network plays the ringback) and the **Ringtone** gate (notification sound switch, **QuietHours**). It answers with exactly one sound or none: **Ringtone**, ringback, busy tone, end tone. Only one sound plays at a time, and a new sound replaces the one before.
- **Mapping from events to sounds:**

  | Situation | Event | Sound |
  |---|---|---|
  | Incoming, ringing | `RingingIncoming`, gate open | **Ringtone**, until answered or ended |
  | Incoming, ringing | `RingingIncoming`, notification sound off or **QuietHours** | none |
  | Incoming, never answered | ended (missed, declined, `AnsweredElsewhere`, `Forwarded`) | stop, then none |
  | Outgoing, not yet ringing | `Calling` | none |
  | Outgoing, remote rings | `Ringing` | ringback, until connected or ended |
  | Outgoing, remote rings, Teams says `noRingBack` | `Ringing` (the engine plays no early media) | ringback, until connected or ended |
  | Outgoing, never connected | `Declined`, `Unavailable`, `NoAnswer`, `Other` (also a failed **Call**) | busy tone, three cycles |
  | Outgoing, never connected | `Cancelled` | none |
  | Connected, any end kind | `Ended` | end tone |
  | Connected | `Reconnecting` | none |

- **Only a network ringback that plays keeps the Hub quiet.** The **Hub** plays the ringback on `Ringing`. A tone from the network has priority only if it actually reaches the user's speaker. Teams `noRingBack` in a provisional answer says the network plays the ringback as early media, but the Teams engine never applies a provisional answer's SDP, so no early media plays and the user would hear silence. Decision (2026-12-10, live bug with a federated callee): the Teams engine reports `Ringing` for every provisional answer, with or without `noRingBack`, and for every `progress` callback with status `ringing`. If the engine ever plays early media, it withholds `Ringing` only from then on. Once rvoip carries SIP, the SIP **Provider** gets the same rule: 183 Session Progress with media that plays means the network plays the ringback, and the **Provider** contract gains a way to say so then.
- **The end kind reaches the Hub.** Today only the end of an incoming ring carries a `CallEndKind`. The Teams Org mapping folds every engine end reason of a placed or connected **Call** into a bare `CallState::Ended`, so the **Hub** cannot tell `Declined` from `Cancelled` or `Normal`. The **Provider** contract gains the `CallEndKind` of a placed or connected **Call**, and the Teams Org mapping passes the engine's end reason through. The engine's `Reconnecting` still maps to `Connected`.
- **The computer plays the sound.** The computer seam the **Hub** installs at start ([ADR-0029](../../adr/0029-computer-lists-call-devices.md), the one the **DeviceCheck** uses) gains "play this sound on this speaker" and "stop". The **Hub** renders the PCM itself: CEPT 425 Hz with the cadences above, at one fixed, moderate level. The PipeWire implementation streams it to the chosen speaker. No new Rust audio library comes in.
- **Speaker choice.** A tone plays on the speaker chosen during the **Call** if there is one, otherwise on the saved **HubCallDevices** speaker, otherwise on the system default. That holds before the **Call** connects too, which is earlier than the moment the **Hub** applies the saved devices to the **Provider**'s media today.
- **The Ringtone keeps its gate.** The **Hub** notification sound switch and **QuietHours** silence the **Ringtone** exactly as telephony-live ticket 02 states. Neither of them silences a **CallTone**. There is no new switch in **Settings**.
- **Teams Org** sends ringing only when the remote side alerts. An Org call to a consumer (`8:live:`) callee is answered by a mixer at once and sends no provisional answer; Teams then invites the callee into the mixer conversation. The engine reports `Ringing` from that mixer acceptance until the callee joins the roster or fails to be added (ticket 05). Hanging up while the callee is still invited ends that conversation for everyone, because leaving it does not stop the invitation (ticket 06). Meetings send no progress, so a meeting has no ringback. Leaving a meeting is a connected **Call** ending, so it plays the end tone.
- **Teams Personal** reports ringing right after the **Call** is placed, without a real remote signal. **Decision (ticket 04, live checks 2026-12-09 and 2026-12-10, user-approved 2026-12-09):** the Teams Personal page plays the ringing in both directions, so the **Hub** asks for no sound while a Teams Personal **Call** rings, incoming or outgoing (whatever the **Ringtone** gate says). Incoming: the page plays its own **Ringtone**; the **Hub**'s doubled it, and the user heard both. Outgoing: since teams-personal-1to1-ring ticket 04 the page places the **Call** itself (it presses its own call button), and the live probe of 2026-12-10 00:41 heard the page's ringback (`Chromium | Playback` on the default speaker) while the **Hub** played none. A short detour on 2026-12-10 had the **Hub** play the ringback, because a **Call** posted from Rust left the page silent; that Rust invitation never reached Teams (flightproxy 400) and is gone. The page's **Ringtone** and ringback are the one place where a page plays a tone instead of the **Hub**, an exception to the option [ADR-0035](../../adr/0035-the-hub-plays-call-tones.md) rejected; it goes to the system default speaker, not the saved **HubCallDevices** speaker. Busy tone and end tone remain the **Hub**'s, on the **Call**'s speaker. Teams Org and SIP are unchanged. **Changed 2026-12-30** (teams-engine-upstream-wave-3 ticket 17): a **Call** the engine placed has no page that rings, so the **Hub** plays its ringback. An incoming ring is still played by the page.
- **Teams Personal end sound (decided 2026-12-10, live probe; the user asked for the busy tone only):** the page plays its own end sound, the media file `Teams_Call_Ended.mp3` (not looped), whenever a Personal **Call** ends, a decline included: on a decline the probe heard the page's `Teams_Call_Ended.mp3` (twice, at the same moment) right after its ringing `Teams_Call_Ringing.mp3`, and then the **Hub**'s busy tone. The page's end sound is silenced on the page: the Personal library **Session** installs a document script on its page (for every new document and once in the current one) that turns `play()` of a media element whose source ends in `Teams_Call_Ended.mp3` into a no-op. No other sound and no **Call** media (`srcObject`) is touched; the script reads no cookies, tokens or storage. End tone and busy tone come from the **Hub** only; the ringing stays with the page. Teams Org pages get no such script.
- **Teams Personal busy tone (decided 2026-12-10, live check):** when the other side declines a placed Personal **Call**, the page leaves its call controls and shows `[data-tid="calling-retry-screen"]` with the alert text «Declined» (`calling-retry-screen-alert-container`) and a Dismiss button (`calling-retry-cancelbutton`); it stays on that screen. The page plays no busy tone of its own there; its end sound `Teams_Call_Ended.mp3` is silenced on the page (see «Teams Personal end sound»), so the busy tone comes from the **Hub** only. So the Personal **Provider** reads that screen: a placed **Call** that never connected and ends on the retry screen ends as `Declined`, and the **Hub** plays the busy tone. Then the **Provider** presses Dismiss, so the page leaves the screen and parks as after every **Call**. Another alert text on the retry screen (for example no answer) ends as `Unavailable`, which also plays the busy tone. A **Call** that ends without the retry screen keeps its end as today. Implemented in ticket 04; the manual check on the headset is open.
- **SIP** stays on the stand-in **Provider** in this spec. The network-ringback rule above is the only SIP decision.

## Testing Decisions

- A good test drives `HubController` with **Call** events from a **Provider** fixture and a stand-in computer. It checks only which sound starts and stops, and on which speaker. It never checks samples, timers, or the PipeWire command line.
- Tests cover each row of the mapping table and each **Ringtone** gate case: notification sound off, **QuietHours**, and both together with a **CallTone**, which must still play.
- Speaker tests: saved speaker before connect, in-call switch before the end tone, system default when nothing is saved.
- Teams Org: an engine `noRingBack` answer yields `Ringing` (no early media plays), each engine end reason yields its `CallEndKind`, and `Reconnecting` yields no end, all from the Teams Org call mapping. These tests drive the real mapping, not a double.
- Prior art: the **DeviceCheck** stand-in in the **Hub** call-device tests, the existing ringtone and **QuietHours** controller tests for telephony-live ticket 02, and the Teams Org call-event mapping tests.
- **Hearing is a manual check.** A checkbox that says the **Hub** plays a sound is ticked only after a person heard it on a headset saved in **HubCallDevices**. A green headless test alone leaves that checkbox open. Telephony-live ticket 02 was closed without that check and never made a sound.

## Out of Scope

- A switch to turn **CallTone**s off, a tone picker, a volume slider.
- A dial tone, a connected chime, and a separate "cannot be reached" announcement.
- Tones for hold, mute, or reconnecting.
- Tones in a **MeetingStage**; Meet, Zoom, and Jitsi keep the provider page's sounds (ADR-0003).
- Wiring rvoip into the SIP **Provider**.
- Sound output on macOS and Windows.

## Further Notes

- Telephony-live ticket 02 is reopened. It closes together with this spec's first ticket, which makes the **Ringtone** audible.
- `docs/FEATURES.md` lists the SIP softphone with `rvoip-sip` as done. In the code, the attached SIP **Provider** is a stand-in that connects at once and carries no audio. rvoip exists only in the `spikes/sip-softphone` spike. That entry needs a separate correction; this spec does not fix it.
- The **Ringtone** keeps the "one short built-in tone" from telephony-live and repeats while the **Call** rings. It must sound different from the CEPT ringback, so the user can tell an incoming **Call** from their own outgoing one.
