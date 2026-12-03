# Feature Spec: Teams Personal 1:1 Calling (Wave 2)

**Status:** ready-for-agent

## Problem Statement

A **Hub** user with a Teams Personal **Account** can search a **DirectoryPerson**, open a **Conversation**, and send messages, but **Anrufen** and **Video** stop at a Wave-2 notice. The same person on a Teams Org **Account** can place, answer, reject, and hang up a native **Call** on the **Hub** **Call** surface. Personal 1:1 is not a **Call** yet, so work and personal Teams do not behave the same for a phone or video call.

## Solution

A Teams Personal 1:1 becomes a **Hub** **Call** on the same surface as an Org **Call**: outgoing and incoming, audio and video, answer, reject, hang up, and mute. Signalling uses the Personal Skype flightproxy conversation and call-control path. TURN credentials are fetched inside the Personal **Session** page with a SkypeToken and never stored in Rust or on disk. The Wave-2 notice goes away for that 1:1. A scheduled Personal meeting stays a **MeetingStage**.

## User Stories

### Place, answer, and end a Personal 1:1

1. As a user, I want **Anrufen** on a Personal **DirectoryPerson** to place an audio 1:1 **Call**, so that a personal contact rings the same way a work contact does.
2. As a user, I want **Video** on a Personal **DirectoryPerson** to place a 1:1 **Call** with the camera on, so that I can start a video call in one click.
3. As a user, I want **Anrufen** and **Video** on a Personal 1:1 **Conversation** header, so that I can call the open chat without searching again.
4. As a user, I want an outgoing Personal **Call** to show dialing and then connected, so that I can tell the other side is being rung.
5. As a user, I want an incoming Personal **Call** to show the same **Hub** banner as an Org **Call**, with caller identity and audio or video, so that I can see who is ringing.
6. As a user, I want to answer an incoming Personal **Call** with audio, so that I can pick up without turning the camera on.
7. As a user, I want to answer an incoming Personal **Call** with video, so that I can join on camera.
8. As a user, I want to reject an incoming Personal **Call**, so that the ring stops and no **Call** connects.
9. As a user, I want to hang up a connected Personal **Call**, so that both sides leave the call.
10. As a user, I want mute and unmute on a Personal **Call** to follow the same control as an Org **Call**, so that I am not stuck muted.
11. As a user, I want a failed Personal dial to show the **Provider** error in the **Hub**, so that a dead route is visible instead of a silent no-op.

### Same Call surface

12. As a user, I want a Personal 1:1 **Call** to use the existing **Hub** **Call** stage, so that I do not learn a second call screen.
13. As a user, I want the in-call companion (`Chat`, `Mails`, `Kalender`) on a Personal 1:1 **Call**, so that the call sits in the same cockpit as an Org **Call**.
14. As a user, I want to leave the **Call** section while a Personal **Call** is up and still see the compact active-**Call** bar, so that the rest of the **Hub** stays usable.
15. As a user, I want Personal **Call** buttons to use the active **InterfaceLanguage**, so that German and English stay consistent with the rest of the **Hub**.

### Two Accounts

16. As a user, I want one active **Call** per **Account**, so that a Personal **Call** does not tear down an Org **Call** on the other **Account**.
17. As a user, I want accepting an incoming **Call** on a busy **Account** to end only that **Account**'s active **Call**, so that the other **Account** is left alone.
18. As a user, I want rejecting an incoming **Call** on a busy **Account** to leave the active **Call** in place, so that a declined ring does not drop the conversation I am already in.
19. As a user, I want the **Context** filter (`Work`, `Personal`, `All`) to keep showing the right **Account** while a Personal **Call** is active, so that a personal call does not flip me into the work context.

### Until the Personal Call path is live

20. As a user, I want Personal **Anrufen** and **Video** to keep the visible Wave-2 notice until a Personal 1:1 can actually be placed, so that the **Hub** does not pretend to dial.
21. As a user, I want that notice to disappear once Personal 1:1 **Call**s work, so that the button does what it says.
22. As a user, I want no **MeetingStage** to open when a Personal 1:1 **Call** cannot be placed, so that a failed dial is an error and not a browser meeting.

### What stays as it is

23. As a user, I want Personal chat list, history, send, and **DirectoryPerson** search to keep working through the existing page-fetch **Session**, so that calling does not replace chat.
24. As a user, I want an Org 1:1 **Call** to keep working as it does today, so that Personal calling does not regress work calls.
25. As a user, I want a scheduled Teams Personal meeting to stay a **MeetingStage**, so that meeting join does not wait on 1:1 calling.
26. As a user, I want Personal **Presence**, typing, read receipts, reactions, edit, delete, files, cards, GIFs, **ScheduledMessage**s, and **Channel**s to stay visibly unavailable, so that this wave does not pretend those exist.
27. As a user, I want a Personal group **Conversation** to offer no 1:1 **Call** action, so that a group call is not started by this wave.

## Implementation Decisions

- **One Hub seam.** Personal 1:1 calling enters through the existing **CallProvider** commands the **Hub** already uses for Org: place with audio or video, answer with audio or video, reject, hang up, and mute. The **Hub** does not grow a second call surface or a Personal-only cockpit.
- **Signalling host.** Personal call setup follows the captured Skype flightproxy path: conversation endpoint state and metadata, call-control incoming and forked legs, and leave on hang-up. It does not reuse the Org `epconv` URL. The Org path stays on that URL.
- **TURN.** A TURN grant is fetched from inside the Personal page with a SkypeToken obtained from the consumer authz route. The grant shape is realm, username, and password. Both `edge.skype.com` and `teams.microsoft.com` trap URLs answered 200 under that SkypeToken in the attach probe; the Personal page itself called `edge.skype.com`. Prefer that host. Work IC3 is not the Personal TURN credential.
- **No consumer tokens in Rust.** SkypeToken and TURN password stay inside the page fetch. Rust sees status and non-secret call state. Nothing is written to `config.toml`, logs, or SQLite. The attach probe's in-page cache is not a product store.
- **Page-fetch allowlist.** Personal page-fetch today refuses hosts other than `teams.live.com`. This wave extends that allowlist only to the Personal signalling and TURN hosts above. Chat fetch stays on `teams.live.com`.
- **Calling realtime.** Personal 1:1 needs the ringable calling Trouter (`go.trouter.teams.microsoft.com`), separate from chat. Chat realtime, **Presence**, and typing are not started for this wave.
- **Identity.** Do not force every Personal participant into `8:orgid`. Profile lookups in the capture used both `8:live` and `8:orgid`. The **Call** uses the MRI the Personal **Session** already resolved for that person.
- **Session shape.** The Personal **Account** keeps its headless Chromium **Session**. Calling may open the second poll handle the Org **CallEngine** already uses, still without native consumer tokens.
- **Gate.** `CallSignalling` stays unresearched, and the **Hub** keeps the Wave-2 notice, until place, answer, reject, hang up, and mute succeed for a Personal 1:1. Screen share, reconnect, and mid-call token renewal are not required to clear that gate.
- **One Call per Account.** The existing busy-**Account** rule applies to Personal as well as Org.
- **Prototype evidence, not a recipe.** The capture spike recorded Skype flightproxy `conv` and `cc/v1` plus Trouter and `edge.skype.com/trap/tokens`. The attach spike recorded that a SkypeToken page-fetch returns a trap grant and that a cookie-only fetch returns 401. Those notes decide the hosts and the token plane. They are not copied in as a client.

## Testing Decisions

Tests assert behaviour at the **Hub** **CallProvider** seam. They do not read private fields of `calling` or scrape the Teams page.

- **Hub seam.** A `HubController` test with a Personal **Account** and a fake Personal call transport places an audio **Call** and a video **Call** from a **DirectoryPerson** and from a 1:1 **Conversation** header, answers and rejects an incoming **Call**, hangs up, and mutes. The Wave-2 notice is absent on that path. A Personal **Account** whose call transport is still unavailable still shows the notice and does not open a **MeetingStage**. An Org **Call** on the other **Account** stays up. Prior art: the Wave-1 **Hub** tests that cover Org dial and the Personal Wave-2 notice.
- **Provider seam.** A Personal call transport test shows outbound signalling goes to the Skype flightproxy conversation and call-control routes, TURN is requested with a page SkypeToken rather than work IC3, and the logged or returned fixture contains no token, cookie, or password. Prior art: Org call transport tests against a fake session, and the Personal page-fetch tests that already refuse unresearched routes.

Live audio between two Personal **Account**s is a human smoke after the automated seam is green. It is not the test that closes a checkbox.

## Out of Scope

- Screen share as a completion gate. The **Call** may carry it when the shared bridge already does. A 1:1 without share is still done.
- Personal group **Call**s.
- A scheduled Personal meeting as a **Call**. It stays a **MeetingStage**.
- **MeetingStage** as a fallback for a Personal 1:1.
- Personal **Presence**, typing, read receipts, reactions, edit, delete, files, cards, GIFs, **ScheduledMessage**s, **Channel**s, and chat realtime.
- Changing Org `epconv` or Org IC3 calling.
- Reconnect and mid-call TURN refresh beyond what the existing **Call** engine already does for a single grant.

## Further Notes

- Grill decisions are reflected above: call-first, real **Call**, in and out, audio and video, same **Hub** surface, one **Call** per **Account**, gate until live.
- Capture: [teams-personal-calling-capture](../../../spikes/teams-personal-calling-capture/README.md). Attach probe: [teams-personal-call-attach](../../../spikes/teams-personal-call-attach/README.md). Research note: [teams-personal-1to1-calling-capture.md](../../research/teams-personal-1to1-calling-capture.md).
- A brand-new Microsoft account does not resolve in Personal people search until that account has signed in to `teams.live.com` once. That is a smoke prerequisite, not a **Hub** feature.
- An org-managed account can refuse consumer chat and calling ("external organization" / calling unavailable). Smoke needs two Personal **Account**s that are allowed to call each other.
- Grounded in ADR-0003, ADR-0004, ADR-0018, ADR-0019, and ADR-0021.
