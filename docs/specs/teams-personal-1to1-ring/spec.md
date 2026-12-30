# Feature Spec: Teams Personal 1:1 Ring (Wave 3)

**Status:** done (2026-12-10, every ticket done). Ticket 03 (2026-12-10) reopened it: hang-up of a placed **Call**, caller cancel before answer, Connected for a placed **Call**. Ticket 04 (2026-12-10) places the outgoing **Call** on the Personal page itself. Ticket 06 (2026-12-10) mutes a Personal **Call** with the page's own mic button.

> **Changed 2026-12-30** by [teams-engine-upstream-wave-3](../teams-engine-upstream-wave-3/spec.md) ticket 17 (owner): the engine places, answers and ends a Personal **Call** in Rust, as for Teams Org. It sends the whole `cpconv` invitation with SDP, endpoint and callback links, so SDP and the TURN grant are in the memory of the **Hub**; they still go to no log and no file. SkypeToken and bearers stay in the page. What this spec says about the page is the fallback: it has the **Call**s until the engine runs, and when it does not start.

## Problem Statement

A **Hub** user can press **Anrufen** on a Teams Personal 1:1 **Conversation**, and the **Hub** drops the Wave-2 notice, but the other phone does not ring. The Personal **Account** can look Offline in another Teams client and still be a ringable endpoint. The **Hub** never shows that incoming **Call**, because the headless **Session** rings inside the page and the **Hub** **Call** surface stays quiet.

## Solution

**Anrufen** on a Personal 1:1 places the same kind of audio invitation a real `teams.live.com` client places, and the **Hub** **Call** surface shows dialing. An incoming ring from that Personal **Session** uses the existing **Hub** incoming **Call** banner. Answer, reject, and hang up stay on that same surface. SkypeToken, TURN password, and SDP stay out of Rust, logs, and disk.

## User Stories

1. As a user, I want **Anrufen** on a Personal 1:1 **Conversation** to invite the other **Participant**, so that their phone rings.
2. As a user, I want that outgoing **Call** to show dialing on the **Hub** **Call** surface, so that I can tell the invitation left the **Hub**.
3. As a user, I want an incoming Personal **Call** on the **Hub** banner I already use for an Org **Call**, with the caller identity, so that I can see who is ringing.
4. As a user, I want to answer that incoming **Call** with audio, so that I can pick up.
5. As a user, I want to reject that incoming **Call**, so that the ring stops and no **Call** connects.
6. As a user, I want to hang up, so that both sides leave.
7. As a user, I want a failed invitation to show the **Provider** error in the **Hub**, so that a dead route is not a silent no-op.
8. As a user, I want the Wave-2 notice to stay when this live ring path is not attached, so that the **Hub** does not pretend to dial.
9. As a user, I want no **MeetingStage** when the Personal 1:1 cannot be placed, so that a failed dial is an error and not a browser meeting.
10. As a user, I want an Org **Call** on the other **Account** to stay up, so that a Personal ring does not tear down a work **Call**.
11. As a user, I want the Offline badge on a Personal **Account** to be irrelevant to the ring, so that a missing presence dot does not block a **Call**.
12. As a user, I want a Personal group **Conversation** to offer no 1:1 **Call**, so that this wave does not start a group call.
13. As a user, I want Personal chat send and history to keep working, so that ringing does not replace chat.
14. As a user, I want SkypeToken and TURN secrets to stay inside the Personal page, so that a ring does not write credentials to disk or logs.

## Implementation Decisions

- **One Hub seam.** Outgoing place, incoming banner, answer, reject, and hang up use the **CallProvider** commands and the **Hub** **Call** surface that Org already uses. No second call screen.
- **Outgoing invitation (ticket 04, user-approved 2026-12-10).** **Anrufen** places the **Call** on the windowless Personal page itself. A page script opens the 1:1 **Conversation** there, unless its `chat-header-<19: id>` already shows, by clicking the list treeitem whose `data-fui-tree-item-value` ends with `|<19: id>`. It waits a few seconds at most for the call button and presses `chat-call-audio-button`, or `chat-call-video-button` for a video **Call**. The page then builds the real `cpconv` invitation (SDP, endpoint, callback links), plays the ringback, and owns the **Call**, as it does after **Annehmen**. Rust posts no `cpconv` and fetches no TURN grant to place. If the page does not list the **Conversation**, or the button does not appear, the place fails with a plain error that the **Hub** shows, and there is no **MeetingStage**. The earlier hand-built invitation from Rust (keys from the 2026-12-06 Firefox capture: `callModalities` `Audio`, `contentType` `application/sdp-ngc-1.0`, `applicationType` `TFL`, `suppressDialout` false) had no SDP blob, no endpoint, and no callback links; flightproxy answered `400 Bad Request` every time, and no such **Call** ever reached Teams (live 2026-12-10).
- **Incoming ring.** The callee **Session** in that capture posted `cc/v1/forked/…/attach` (200) and `cc/v1/incoming/…/progress` (202) with MRI class `8:live`. That progress is what becomes the **Hub** incoming **Call**. The **Hub** does not scrape the headless page for a banner.
- **Hang-up.** Every Personal **Call** lives on its page, so hang-up presses the page's Hang up or Leave, and reject presses Decline call. Rust posts no `conv/…/leave` and no `updateEndpointState`: the chat's `19:` ID is not the **Call**'s `conv` ID, and the page knows the **Call**'s own. The placed-call links from the `cpconv` answer (ticket 03 B) are gone with the Rust invitation (ticket 04). Mute presses the page's `Mute mic`, unmute its `Unmute mic`; a press is skipped when the page already shows the wanted state (ticket 06).
- **Answer and reject.** They use the same incoming call-control leg the Personal page already uses. The test records the path the transport posts. It does not invent a body that the capture did not keep.
- **Windowless Personal Call (2026-12-09, ticket 02).** A Personal **Call** lives in the windowless page that rang or placed it. The **Hub** does not restart that **Session** with a window when the **Call** connects, and therefore does not restore it afterwards. Sound comes from the windowless page. This deliberately changes the window rule of [ADR-0015](../../adr/0015-teams-session-without-a-window.md) for Teams Personal: a restart killed the page and the **Call** with it.
- **Connected comes from the page.** The page's call controls read tells dialing from in-call: Leave or Hang up together with `[data-tid="call-status"]` («Calling …») is dialing, Leave or Hang up without it is in-call (live probe 2026-12-10). A placed **Call** is Connected once the page shows in-call after it showed dialing, and it ends in the **Hub** on the tick the page's call controls are gone (the callee hung up, declined, or did not answer). Annehmen presses the page Accept and leaves the **Call** at Dialing. The **Hub** shows Connected once the page that rang shows Leave (or Hang up) and no Accept. Right after Accept the page shows no call controls for about 2 s (live capture 2026-12-09); that gap is not an end. A page without call controls ends the **Call** in the **Hub** only after it was in the **Call**, or when the gap outlasts a bounded number of page reads. A ring's `groupChat.threadId` is the chat's `19:` ID, not the **Call**'s `conv` ID, so reject and hang-up of an incoming **Call** press Decline call and Hang up on that page.
- **Secrets.** SkypeToken, TURN password, and the SDP blob stay in the page. Rust stores status and non-secret **Call** state only.
- **Presence.** A green or grey presence dot is not part of this wave. The ring path does not wait for **Presence**.
- **Gate.** The Wave-2 notice remains until this transport is the one **Anrufen** uses. Attaching a transport that posts an empty body does not clear the notice.

## Testing Decisions

Tests drive observable **Call** state at the **Hub** and the posted host, method, and non-secret body keys at the Personal call transport. They do not parse private engine fields or store SDP.

- **Hub seam.** A `HubController` test with a Personal **Account** uses the real Personal call transport behind a page fetch that records posts and can emit the captured progress. **Anrufen** on a 1:1 **Conversation** shows dialing. A progress event shows the existing incoming banner. Answer, reject, and hang up change that **Call** state. A group **Conversation** does not place a 1:1. An Org **Call** on the other **Account** stays up. Prior art: the Wave-2 **Hub** tests for the Personal notice and the Org incoming banner.
- **Provider seam.** Place runs the page script that presses the **Conversation**'s call button and posts nothing from Rust; a page that cannot place returns a plain error. The page's call controls read tells dialing from in-call. No SkypeToken, cookie, or TURN password reaches Rust. Progress becomes an incoming offer. The page-fetch allowlist still refuses unrelated hosts, and chat fetch stays on `teams.live.com`. Prior art: `personal_live_signalling` and the Org call transport tests.

Live audio between two Personal **Account**s is a human smoke after the seams are green. It does not close a checkbox.

## Out of Scope

- Video as a completion gate.
- Personal group **Call**s.
- A scheduled Personal meeting. It stays a **MeetingStage**.
- **Presence**, typing, and the rest of the Personal chat gaps.
- Screen share, reconnect, and mid-call TURN refresh.
- Changing Org `epconv` or Org calling.
- Re-opening the done Wave-2 tickets. Those checks pass while the phone stays silent.

## Open Follow-ups

- A Personal video **Call** has no picture while the page stays windowless. Not solved here.
- An outgoing Personal **Call** placed from Rust stayed at ringing in the **Hub** (ticket 03 D). Ticket 04 places it on the page, whose call controls report dialing, in-call, and the end. Open until the manual check of ticket 04 confirms it live.
- A caller who hangs up before the Personal ring is answered leaves the page ringing for about 60 s (live 2026-12-10), and the **Hub** with it: no caller-cancel signal reaches the **Hub**. Open until a capture (ticket 03).

## Further Notes

- Wave 2 (`teams-personal-1to1-calling`) is done and merged. Its tickets check hosts and a secret-free grant. They treat an empty post as a placed **Call**.
- Capture: [teams-personal-calling-capture](../../../spikes/teams-personal-calling-capture/README.md), section «2026-12-06 — ring while the Hub still shows Offline».
- Smoke needs the two Personal **Account**s that already called each other on 2026-12-06. The callee looked Offline in Firefox and still received `progress`.
