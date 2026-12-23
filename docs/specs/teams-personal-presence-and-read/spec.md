# Feature Spec: Teams Personal Presence and Read

**Status:** done (2026-12-10: both tickets passed the manual check; ticket 01's live `getpresence` bug, non-MRI ids, a retry every tick and missing consumer client headers, was fixed and passed the re-check the same evening)

## Problem Statement

A Personal 1:1 **Conversation** in the **Hub** shows no **Presence** for the other **Participant**, while Teams on the phone shows Available or Busy. The Personal **Provider** answers every **Presence** question with NotResearched. Opening a Personal **Conversation** in the **Hub** does not mark it read either: `mark_read` is gated, so the unread dot comes back on the next refresh and the other side keeps «Gesendet».

## Solution

The Personal **Provider** reads **Presence** from the same consumer presence service the Teams web page uses, through the existing page fetch on `teams.live.com`. The **Hub** shows it on the **Conversation** row and header the way it does for Org. Opening a Personal **Conversation** in the **Hub** marks it read on the consumer chat service with the same read-horizon property Org writes.

## User Stories

1. As a user, I want the **Presence** of the other **Participant** on a Personal 1:1 row, so that I can see whether they are Available or Busy before I write or call.
2. As a user, I want that **Presence** to follow a change on the other side within a refresh, so that a stale Available does not stay.
3. As a user, I want my own Personal **Account** **Presence** in the **Hub**, so that the **Account** is not stuck on NotResearched.
4. As a user, I want opening a Personal **Conversation** to mark it read in Teams, so that the unread dot stays gone and other Teams clients agree.
5. As a user, I want a refused read or presence request to show the **Provider** error once, so that a dead route is not silent.
6. As a user, I want SkypeToken and cookies to stay in the page, so that **Presence** and read add no secret to Rust or disk.

## Implementation Decisions

- **Presence read (captured 2026-12-10).** The page posts `POST https://teams.live.com/ups/global/v1/presence/getpresence/` with a JSON list of `{"mri": "<mri>"}` entries (it also sends an `etag` it got before; the **Hub** may leave it out). The answer is a list of `{"mri", "presence": {"availability", "activity", "deviceType"?, "lastActiveTime"?}, "etag", "etagMatch", "status"}`. Seen values: `Available`, `Busy`. A phone account's MRI class is `8:live`. An Org peer is asked as `8:orgid:<guid>`: in the capture of 2026-12-10 16:47–16:53 the page posted `[{"mri": "8:orgid:<guid>", "etag": …}]` and got 200 with `presence.sourceNetwork: "Federated"`, `availability`/`activity` `Available`, `status: 20000`. The **Hub** keys such a peer by its bare objectId, so the **Provider** sends a bare objectId as `8:orgid:<guid>` and files the answer under the objectId; any other id without `8:` stays out of the body (one such entry made Teams answer 400 to the whole request, live 2026-12-10). Headers (live 2026-12-10 ~19:30): without them Teams answers 400 `{"message": "Unexpected Network for Consumer client. Consumer client type header must not be empty. Network:Teams"}`; the page's own 200 request carries `x-ms-client-consumer-type: teams4life`, `x-ms-client-type: cdlworker`, `x-ms-client-version`, `x-ms-client-caller`, `behavioroverride: redirectAs404`. The **Provider** sends the first two (no secret; version, caller and behavioroverride are left out until one is needed), and no auth, cookie or token header. The **Provider** maps `availability` to **Presence** the way Org maps its own presence answer. Amended 2026-12-23 ([hub-upstream-ui-ports 09](../hub-upstream-ui-ports/issues/09-no-offline-without-a-device.md)): for another **Participant** an unknown value, and «Offline» without a `deviceType`, is unknown and shows no mark. For the own **Account** unknown values still map to Offline.
- **Presence changes.** The page receives changes as Trouter pushes from `Microsoft.Skype.Presence.App` with body `{"presence": [ {"mri", "etag", "presence": {…}} ]}` (Available → Busy → Available arrived within seconds, live 2026-12-10). This spec refreshes by repeating `getpresence` for the **Participant**s of visible Personal **Conversation**s, on the cadence Org uses for its presence refresh. Taking the Trouter push is a later step.
- **Own Presence.** The **Account**'s own MRI goes into the same `getpresence` list. The page reports its own endpoint with `PUT https://teams.live.com/ups/global/v1/me/endpoints/` (`activity`, `availability`, `activityReporting: Transport`, `deviceType: Web`); the **Hub** does not publish a Personal **Presence** choice in this spec.
- **Read.** `mark_read` on a Personal **Conversation** writes the read horizon with `PUT https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations/<id>/properties?name=consumptionhorizon`, body `{"consumptionhorizon": "<last arrival ms>;<now ms>;0"}`, the shape Org writes on its regional chat service. The consumer chat service is the same chatsvc API (`/api/chatsvc/consumer/v1/…`; the page was seen calling `…/users/ME/conversations/<id>/messages` and the per-member read-horizon list there). The headless page never wrote a read horizon in the 2026-12-10 capture, also not with the chat open and simulated mouse activity, so this route is not captured from the page. It counts as researched once the manual check shows the effect: the unread dot stays gone after a list refresh, and the phone shows the message as seen.
- **Transport.** Both requests go through the existing Personal page fetch, which already allows `https://teams.live.com/`. No new host.
- **Gate.** `PersonalOperation::Presence` and `PersonalOperation::ReadReceipts` become researched in the chatsvc personal protocol; the other gated operations stay gated.

## Testing Decisions

- **Provider seam.** A recording page fetch: `presence_for_participant` after a refresh returns the mapped **Presence** from a canned `getpresence` answer, and the posted body carries the **Participant** MRIs and no secret. `mark_read` posts the `consumptionhorizon` PUT on the consumer path with the newest arrival time of that **Conversation**. A refused request returns the **Provider** error.
- **Hub seam.** A `HubController` test with a Personal **Account**: a visible 1:1 row shows the **Participant** **Presence** after the refresh; opening the **Conversation** reaches the Personal `mark_read` and the row stays read after the next list refresh. Prior art: the Org presence and mark-read **Hub** tests.

## Out of Scope

- Trouter presence push for Personal.
- Publishing a Personal **Presence** choice (Busy, Away) from the **Hub**.
- Read receipts of the other side (who has seen my message).
- Personal group **Conversation**s beyond what the same calls cover.

## Further Notes

- Capture 2026-12-10 on xbabel's windowless Personal Chromium, with DevTools attached to the page, its service worker, and its workers (hosts, paths, header names, JSON key shapes only; no IDs or tokens kept here). The phone account changed its status to Busy and back and sent messages.
- The capture also saw a `GET` of the per-member read-horizon list (`…/consumptionhorizons`) when the page opened the chat; its answer lists each member's `consumptionhorizon` and `messageVisibilityTime`. That is the other side's read state, out of scope here.
