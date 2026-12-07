# Feature Spec: Teams Personal Avatars (Wave 2, Consumer Participants)

**Status:** `ready-for-agent`. Four tickets under `issues/`: 01 → 02 → (03 ∥ 04). Decisions: [ADR-0032](../../adr/0032-one-avatar-per-participant-from-the-account-that-serves-it.md). Evidence: spike `spikes/teams-personal-avatar-fetch` on branch `spike/teams-personal-avatar-fetch`. Builds on [avatars-and-channel-logos](../avatars-and-channel-logos/spec.md) (Wave 1, done).

## Problem Statement

Consumer **Participant**s (Teams MRI `8:live:…`, from a personal Microsoft account) never get an **Avatar** in the **Hub**. Dan Sample, Lori W. Collins, and the user's own consumer identity show a monogram in every list, header, stream, and **Call** tile, although the real Teams Personal client shows their photos. Wave 1 fetches photos only through a Teams Org **Account**. For consumer identities Org answers with a silhouette or an initials image, and Graph has no mailbox for them. Teams Personal was left out of Wave 1.

The same human also looks different depending on where they appear. A consumer **Participant** in an Org **Conversation** and the same **Participant** in a Personal **Conversation** each have their own cache key tied to the Org route. The user's work identity (`8:orgid:…`) inside a Personal **Conversation** gets no **Avatar** either, although the Org **Account** could serve one.

## Solution

Every **Avatar** belongs to the **Participant**, keyed by its MRI, and the **Account** that can serve it fetches it (ADR-0032). A connected Teams Personal **Account** serves `8:live:` **Participant**s. It reads the **Participant**'s `imageUri` from `fetchShortProfile`, then loads the photo through the Teams Personal MT `profilepicturev2` proxy inside its own page, with the cookie that page already holds. A connected Teams Org **Account** keeps serving `8:orgid:` **Participant**s, including when they appear in a Personal **Conversation**. The photo then appears wherever that **Participant** appears: Chats and Groups rows, the open **Conversation** header, message senders in Group and **Channel** streams, **Today**, the **Call** Cockpit, and **People** when the **Participant** resolves to a **Person**.

A **Participant** without an `imageUri`, a bot, or a **Participant** whose serving **Account** is not connected keeps the **Hub**'s own monogram. The **Hub** never shows a **Provider**'s silhouette or initials image. No supplier connected means no fetch and no negative marker, so the photo arrives as soon as the matching **Session** connects.

## User Stories

1. As a user with a Teams Personal **Account**, I want each consumer Direct **Conversation** in the Chats list to show the other **Participant**'s real **Avatar**, so that I recognise people at a glance.
2. As a user, I want the open Personal **Conversation**'s header to show the same **Avatar** as its row, so that the list and the stream agree.
3. As a user, I want a consumer **Participant** who appears in an Org **Conversation** (for example a federated Direct with Dan Sample) to show the photo the Personal **Account** serves, so that one person has one face across my **Account**s.
4. As a user, I want my own work identity, when it appears in a Personal **Conversation**, to show the photo my Org **Account** serves, so that the rule works in both directions.
5. As a user, I want consumer message senders in Group and **Channel** streams to show their own **Avatar**, never the Group or **Channel** **Logo**, so that I can tell who wrote what.
6. As a user on a 1:1 **Call** with a consumer **Participant**, I want the camera-off tile and the participant chip to show their **Avatar**, so that the **Call** Cockpit matches the Chats list.
7. As a user, I want the **Today** unread column to show the same **Avatar** as the Chats row, so that every surface agrees.
8. As a user whose consumer **Participant** resolves to a **Person**, I want **People** to show that **Avatar** when no other photo source has one, so that the person page is not a monogram while the chat row has a photo.
9. As a user, I want a consumer **Participant** without an uploaded photo to show the **Hub**'s own monogram, so that missing photos look the same everywhere and never show a **Provider**'s initials image.
10. As a user, I want bots and service identities to keep the monogram without any fetch, so that the **Hub** does not hit the network for identities that have no photo.
11. As a user who starts the **Hub** before the Personal **Session** is connected, I want consumer **Avatar**s to appear as soon as that **Session** connects, without waiting a day, so that a slow start never hides photos.
12. As a user without any Teams Personal **Account**, I want consumer **Participant**s in Org **Conversation**s to keep the monogram quietly, so that nothing is retried in a loop and nothing breaks.
13. As a user whose Personal **Session** drops, I want already cached **Avatar**s to stay visible, so that a reconnect does not blank the list.
14. As a user, I want a fetched **Avatar** to stay for seven days and a known "no photo" for one day, so that the **Hub** does not keep asking Microsoft.
15. As a user, I want the Refresh action in the Chats list to retry consumer **Avatar**s marked as missing right away, so that a newly uploaded photo shows when I ask for it.
16. As a user, I want a consumer **Participant** who appears with two different MRIs to be fetched under each MRI on its own, so that the **Hub** never shows one person's photo on another identity.
17. As a user, I want **Avatar** loading never to block opening the **Hub** or scrolling a list, so that the shell stays responsive while photos arrive.
18. As a privacy-conscious user, I want consumer photos cached only in the local avatar cache, outside **HubBackup**, with no SkypeToken, bearer, or cookie written to disk, so that photos never carry credentials.
19. As a user, I want a transient failure (network, expired page token) to back off and retry later instead of marking the **Participant** as having no photo, so that a bad minute does not hide a photo for a day.
20. As a developer, I want the Teams Personal page-fetch to return binary answers in the same `{base64, contentType}` shape as the Org transport, so that the photo path reuses the Wave 1 decoding.
21. As a developer, I want Personal page-fetch to stay limited to `teams.live.com` for this path, so that **Avatar** loading does not widen the credential surface.

## Implementation Decisions

- **One Avatar per Participant (ADR-0032).** The **Avatar** cache key is the **Participant**'s MRI under a key neutral to the **Provider** that both Teams **Account** kinds share. It replaces the Org-named key for **Participant** photos. Existing Org photos already in the cache may be fetched once more under the new key. No migration of cache files.
- **Supplier by MRI kind, not by Conversation.** The **Hub** picks the serving **Account** from the MRI:
  - `8:live:` → a connected Teams Personal **Account** (the **Conversation**'s own **Account** when that is Personal, otherwise the first connected Teams Personal **Account**).
  - `8:orgid:` → the **Conversation**'s Teams Org **Account**, otherwise the first connected Teams Org **Account**.
  - Any other MRI kind (bots, `28:…`) → no fetch, monogram.
- **Queue gate.** A **Participant** is queued only while its serving **Account**'s **Session** is `Connected`. No serving **Account** connected → not queued, no negative marker. This extends the Wave 1 Org gate to Personal.
- **Hub controller.** The pending-fetch collection covers Direct **Conversation**s on both Teams **Account** kinds, **Call** **Participant**s, and stream senders with a known MRI. Resolution of a row, header, sender, chip, or **Person** looks up the neutral key first. Background loading, batching, and the five-minute error backoff stay as in Wave 1.
- **Teams Personal provider.** The Teams Personal `ChatProvider` implements `avatar_photo_fetcher(User, mri)`. The fetcher:
  1. posts the MRI to `fetchShortProfile` on `teams.live.com` and reads `imageUri` and `displayName`;
  2. returns `Ok(None)` when `imageUri` is empty: no proxy call, so the **Provider**'s initials image never reaches the cache;
  3. otherwise GETs `https://teams.live.com/api/mt/beta/users/{mri}/profilepicturev2?displayname={displayName}&imageUri={imageUri, URL-encoded}&size={size}` as a binary request through Personal page-fetch;
  4. maps `404` to `Ok(None)`, other non-success statuses and transport errors to `Err` (backoff, no marker), and success to the image bytes and content type.
- **Wire shape from the spike.** This request returned a real JPEG for 4 of 4 consumer contacts when fetched in the page with `credentials: include`; without `imageUri` it returned `404` or a server-made initials JPEG:

  ```text
  GET https://teams.live.com/api/mt/beta/users/8:live:.cid.<hex>/profilepicturev2
      ?displayname=Dan%20Sample
      &imageUri=https%3A%2F%2Fsubstrate.office.com%2Fprofile%2Fv1.0%2Fusers%2Fcid%3A<HEX>%2Fimage%2F%24value%3FhashKey%3D''
      &size=HR64x64
  → 200 image/jpeg (real photo)
  ```
- **Engine page-fetch binary support.** Personal page-fetch carries the request's binary flag into the page script. For a binary request the script reads the body as bytes and answers `{base64, contentType}`, the shape the session transport already uses for `binary_get`. JSON requests are unchanged. The `teams.live.com` / flightproxy / trap allow-list is unchanged.
- **Placeholders are not Avatars.** The Wave 1 silhouette rule stays for Org. The Personal path avoids the initials image by not calling the proxy without `imageUri`.
- **Cache and freshness.** Same `AvatarCache` under `$XDG_CACHE_HOME`, seven-day positive TTL, 24-hour negative marker (format `v2`), and the existing Refresh retry. The `hashKey` inside `imageUri` is not used for invalidation.
- **Two MRIs, two keys.** MRIs are never merged. Joining identities is **Person** merge, outside this spec.
- **Facts to verify while building, not decisions:** the largest `size` the proxy serves up to 240 px (the spike used `HR64x64`; the Org path stores 240×240), and that the imageauth cookie is set in the windowless Personal **Session** before the first fetch. If the cookie is missing, the proxy fails as an error and backs off; it must not write a negative marker.

## Testing Decisions

- A good test drives external behaviour at the named seam and asserts what the user would see: which **Participant** gets queued against which **Account**, which path a row resolves to, what the fetcher returns. It does not assert private helpers, cache file names, or JS internals.
- **Hub seam (`HubController`), primary.** Drive the pending-fetch collection, the provider fetcher lookup, the fetch-result application, and the resolve functions with fake connected and disconnected Teams Personal and Teams Org providers. Cover: `8:live:` in a Personal and in an Org **Conversation** → queued against the Personal **Account**; `8:orgid:` in a Personal **Conversation** → queued against the Org **Account**; bots → never queued; no Personal **Account** connected → not queued and no marker; one stored photo → the same path for the Org row, the Personal row, the sender line, and the **Call** chip. Prior art: the Wave 1 controller avatar tests.
- **Provider seam (Teams Personal).** Drive `avatar_photo_fetcher(User, mri)` with a fake message transport scripted per URL: `fetchShortProfile` with and without `imageUri`, proxy `200` with base64 bytes, `404`, `401`, and transport error. Assert `Some(bytes, content type)`, `None` without any proxy request, `None` on `404`, and `Err` on the rest. Assert the proxy URL carries the encoded `imageUri` and `displayname`. Prior art: the Teams Org photo fetch tests with a fake transport.
- **Engine seam (`chatsvc` Personal page-fetch).** Unit-test that a binary request carries the binary flag in the page-script arguments and that a binary page answer maps to `{base64, contentType}`. A JSON request stays unchanged. Prior art: the existing page-fetch argument and answer tests. The JS itself is covered only by the spike's live run.
- Run `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` per ticket.

## Out of Scope

- Matrix, Slack, and Nextcloud Talk **Avatar**s (the rest of Wave 2).
- Merging several MRIs, or a consumer and an Org identity, into one **Participant** or **Person**.
- Teams Personal **Channel** or team **Logo**s, and Group **Conversation** pictures (the merged multi-person group image).
- Using `hashKey` or ETags to detect a changed photo before the TTL ends.
- Fetching substrate `imageUri` directly or through any route other than the Teams Personal MT proxy.
- Showing **Provider** initials images or silhouettes.
- Changing the Org fetch route beyond moving it to the neutral key.

## Tickets

- [01: Arbeitsidentität in Personal-Conversations zeigt den Org-Avatar](issues/01-participant-avatar-key-and-org-supplier.md)
- [02: Consumer-Avatar in Personal-Direct-Conversations](issues/02-consumer-avatar-on-personal-directs.md) (blocked by 01)
- [03: Consumer-Participant in Org-Conversations bekommt das Personal-Foto](issues/03-consumer-participant-in-org-conversations.md) (blocked by 02)
- [04: Consumer-Avatar auf allen Flächen](issues/04-consumer-avatar-on-every-surface.md) (blocked by 02)

## Further Notes

- Diagnosis that led here (Teams Org tenant, 2026-12-07): Graph answered `404 ImageNotFound` for members without an uploaded photo and `404 ErrorNonExistentStorage` for guests, bots, and external or consumer users; Org MT returned the silhouette for all of them. The real Teams Org client also shows only initials images for those people. So consumer photos are the only real gap, and only Teams Personal can fill it.
- Direct substrate `imageUri` fails outside the browser (`200`, empty body, `x-proxyerrormessage: The network is busy`) and is CORS-blocked inside the page. Only the MT proxy works.
- Personal page-fetch adds the in-page SkypeToken to every request. The spike's working fetch used only the page cookie. If the extra header changes the proxy's answer, the binary path may send without it. Verify in the first ticket.
