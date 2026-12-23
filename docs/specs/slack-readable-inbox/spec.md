# Feature Spec: Slack Readable Inbox

**Status:** ready-for-agent

Follows [work-chats-slack](../work-chats-slack/spec.md) and [ADR-0011](../../adr/0011-slack-chat-provider.md). Rail membership stays [ADR-0029](../../adr/0029-chats-groups-and-channels-rail.md).

## Tickets

- [01: Classic user token Session in Settings](issues/01-classic-user-token-session.md) (`ready-for-agent`)
- [02: Offline boot, reauth, duplicate, Slack sentences](issues/02-offline-boot-reauth-duplicate.md) (`ready-for-agent`)
- [03: Membership list with Participant names](issues/03-membership-list-with-names.md) (`ready-for-agent`)
- [04: Unread and latest line in the background](issues/04-unread-and-latest-line.md) (`ready-for-agent`)
- [05: Readable open Conversation](issues/05-readable-open-conversation.md) (`ready-for-agent`)
- [06: Open Conversation refreshes every minute](issues/06-open-conversation-minute-refresh.md) (`ready-for-agent`)
- [07: Owner live check](issues/07-owner-live-check.md) (`ready-for-human`)

## Problem Statement

A Slack **Account** can sit in **Settings**, yet **Chats** and **Gruppen** stay empty or unreadable. An App-Level token (`xapp-`) is stored as if it were a user **Session**. Paste asks for team id and user id by hand, so a channel id can land as the user id. Even with a classic user token (`xoxp-`), Direct titles are Slack user ids, the latest line is blank, unread counts are missing for Groups, and the open **Conversation** shows neither sender nor «Du». A mark-read failure blocks opening. The **Hub** then looks as if Slack had no **Conversation**s.

## Solution

The Slack **Provider** accepts only a classic user token and proves it with `auth.test` carrying a user id. **Settings** paste needs that token and an optional label; team id, team name, and user id come from Slack. OAuth stays available when the URL is `oauth`. The **Hub** lists memberships the signed-in person already has: IMs as Direct on **Chats**, MPIMs and private Slack channels as Group on **Gruppen**. Titles are **Participant** names. Unread counts and the latest line fill in the background, at most once a minute per Slack **Account**, newest activity first. Opening shows the latest fifty lines with sender names, «Du» on the user's own lines, «Bot» when a bot line has no user, and «Datei» when a line has a file and no text. A Slack mark-read failure still leaves the **Conversation** open and keeps the unread badge until mark succeeds. Public Slack channels, Socket Mode, replies, file download, reactions, and Huddles stay later work.

## User Stories

1. As a user, I want to paste a classic Slack user token (`xoxp-`) with an optional display label, so that I can connect without typing team id or user id.
2. As a user, I want the **Hub** to take team id, team name, and user id from `auth.test`, so that a mistyped id cannot label the **Account**.
3. As a user, I want an App-Level token (`xapp-`), a bot token (`xoxb-`), or a rotated token (`xoxe.…`) refused at connect and at reauth, so that the wrong Slack credential never becomes a **Session**.
4. As a user, I want `auth.test` without a user id to count as Offline, so that an App-Level token is not treated as Connected.
5. As a user, I want OAuth still to start when the Slack URL is `oauth`, so that loopback PKCE remains the second connect path.
6. As a user, I want the Slack connect button to say «Verbinden», so that Slack is not labelled as calendar discovery.
7. As a user, I want the Slack **Settings** hint to name the required user scopes, including `im:write`, `mpim:write`, and `groups:write`, so that I can grant mark-read before the list stays empty.
8. As a user, I want the user token only in the OS keyring, so that `config.toml` never holds a Slack secret.
9. As a user, I want a second Slack **Account** with the same team id and user id refused, with a pointer to reauth, so that one person and one team stay one **Account**.
10. As a user, I want a different Slack team or a different Slack user still allowed as another **Account**, so that Work and Personal teams stay side by side.
11. As a user, I want Slack reauth to replace the keyring secret, prove the new token, rewrite team and user ids from `auth.test`, and attach a fresh Slack **Provider**, so that the live **Session** matches the new secret without an app restart.
12. As a user, I want a successful paste or reauth to start a background Slack list refresh at once, so that **Conversation**s appear without waiting for the next poll.
13. As a user, I want boot with a stored token that is not a classic user token, or whose `auth.test` has no user id, to keep the **Account**, mark the **Session** Offline, and show the reconnect sentence, so that a bad secret is visible and nothing is deleted in silence.
14. As a user, I want Slack list, token-type, and missing-scope failures as Slack sentences on **Chats** and **Gruppen**, so that «Inbox failed» is not the only clue.
15. As a user, I want those same Slack sentences in **Settings** when connect or reauth fails, so that the shell and the list agree.
16. As a user, I want Slack IMs on **Chats**, so that a Direct sits with other Directs.
17. As a user, I want Slack MPIMs and private Slack channels on **Gruppen**, so that a Group stays off the Direct list.
18. As a user, I want public Slack channels absent, so that the workspace catalog does not flood the **Hub**.
19. As a user, I want the Slack list to include only **Conversation**s I already belong to, so that membership is the inbox.
20. As a user, I want every page of that membership list, so that a workspace larger than one Slack page still appears.
21. As a user, I want a Direct title to be the other **Participant**'s display name, so that the row is not a user id.
22. As a user, I want an MPIM title to join the other **Participant**s' display names, without my own user, so that the row is not an `mpdm-…` slug.
23. As a user, I want a private Slack channel title to stay the channel name, so that the Group remains recognisable.
24. As a user, I want a missing display name to fall back to the Slack user id, so that a row still has a title.
25. As a user, I want the user directory paged in full, so that a large workspace still resolves names.
26. As a user, I want the first Slack list to show memberships with titles as soon as names are known, so that **Chats** and **Gruppen** are not blank while unread and preview catch up.
27. As a user, I want unread count and latest line filled in the background, at most once a minute per Slack **Account**, newest `updated` first, so that the one-second tick does not wait on Slack.
28. As a user, I want leftover **Conversation**s enriched on the next minute, with the last cached preview still shown, so that Slack rate limits do not blank the list.
29. As a user, I want a Direct unread count from Slack's display unread on that IM, so that the **Chats** badge matches Slack.
30. As a user, I want a Group unread count from messages newer than `last_read`, skipping my own lines, stopping at 99, so that **Gruppen** can badge when Slack sends no unread field.
31. As a user, I want `last_read` of all zeros to mean never opened, counting up to 99, so that a never-read Group still badges.
32. As a user, I want the latest line to be the latest real chat text, so that the row reads as chat.
33. As a user, I want a latest line that is a file without text to show «Datei», so that the preview is not empty.
34. As a user, I want join and leave lines skipped when choosing the latest line, so that the preview is not a membership notice.
35. As a user, I want a **Conversation** with no chat line and unread zero dropped after enrichment, so that never-written IMs leave the list.
36. As a user, I want that drop remembered in the local cache, so that the next start does not flash empty rows.
37. As a user, I want the 183-day activity window to apply to Slack **Conversation**s using `updated`, so that Slack follows the same list rule as other **Account**s.
38. As a user, I want a Slack **Conversation** with no activity timestamp to stay listed, so that a missing `updated` does not hide it.
39. As a user, I want the **Context** filter to hide Slack **Conversation**s outside the active **Context**, so that Work and Personal stay separate.
40. As a user, I want the cached Slack list to stay visible when Slack is down, so that an Offline **Session** does not wipe titles already stored.
41. As a user, I want opening a Slack **Conversation** to show the latest fifty lines, oldest first, so that I can read in the **Hub**.
42. As a user, I want each line to show the sender's display name, so that a Group is readable.
43. As a user, I want my own lines marked as mine («Du» in the German **Hub**), so that I can tell my text from the other side.
44. As a user, I want a bot line without a user to show the message username, or «Bot» when that username is missing, so that app posts are named.
45. As a user, I want a line with a file and no text to show «Datei» in the stream, so that the line is not blank.
46. As a user, I want fenced code on a Slack line to stay a **CodeBlock**, so that existing code display still works.
47. As a user, I want opening to mark the Slack **Conversation** read when mark succeeds, so that the badge clears in the **Hub** and in Slack.
48. As a user, I want a Slack mark-read failure to leave the **Conversation** open, keep the unread badge, and show the Slack sentence, so that a missing write scope does not block reading.
49. As a user, I want the unread badge of other chat **Provider**s to clear with the open, so that keeping the count after a failed mark stays on Slack. A failed mark there no longer fails the open: mark read runs in the background, and a failure is logged and shows nothing ([ADR-0038](../../adr/0038-chat-actions-through-one-background-pair.md)).
50. As a user, I want to send plain text in an open Slack **Conversation**, so that I can reply without the Slack app.
51. As a user, I want a failed send to keep the list and show the error, so that Slack being down does not wipe other **Hub** state.
52. As a user, I want an open Slack **Conversation** to refresh its latest fifty lines in the background on the same one-minute cadence, so that new lines appear without Socket Mode.
53. As a user, I want Quiet Hours to keep gating sound and desktop notify per **Context**, so that unread badges still update.
54. As a user, I want enabling or disabling a Slack **Account** to keep working as today, so that I control whether that **Account** syncs.
55. As a user, I want automated tests to use a fake Slack **Provider** or mock HTTP, so that CI needs no live Slack team.
56. As the owner, I want to reconnect the existing Slack **Account** with a classic user token and see IMs on **Chats** and private Slack channels on **Gruppen**, so that the live **Hub** matches this spec.

## Implementation Decisions

- Stay on the existing in-tree Slack **Provider** and `ChatProvider` contract (ADR-0011). No new crate.
- **Session** credential: classic user token only (`xoxp-`). Reject `xapp-`, `xoxb-`, and any `xoxe.` prefix before the token is stored. `auth.test` must return `ok` and a user id; otherwise the **Session** is Offline. Token rotation and refresh stay out.
- **Settings** paste: optional label and user token. Team id, team name, and user id written from `auth.test`. OAuth loopback PKCE remains when the URL is `oauth`. Connect commit label is «Verbinden» / «Connect». The hint lists user scopes: `groups:read`, `groups:history`, `groups:write`, `im:read`, `im:history`, `im:write`, `mpim:read`, `mpim:history`, `mpim:write`, `chat:write`, `users:read`.
- Secrets stay in `SecretStore`. Config keeps non-secret team id, team name, user id, enabled, **Context**, and **Account** link. Existing config fields stay `#[serde(default)]` compatible.
- Duplicate rule: refuse add when an existing Slack **Account** already has the same team id and user id; tell the user to reauth that **Account**.
- Reauth for Slack: validate the new token, store it, update non-secret ids from `auth.test`, replace the in-memory **Provider**, start background list refresh.
- Boot restore: if the stored token fails the user-token rule or `auth.test` has no user id, do not treat the **Session** as Connected; keep the **Account**; surface the reconnect sentence.
- List: `users.conversations` with `types=im,mpim,private_channel`, `exclude_archived`, follow `next_cursor` until Slack returns no further page. Map IM → Direct, MPIM and private → Group. Drop public channels. Names from paged `users.list`. Direct title = other **Participant** display name or real name. MPIM title = other **Participant** names; `conversations.members` when the membership list is not on the row. Private channel title = channel name.
- First list publish: memberships and titles. Enrichment (unread + latest line) runs in the Slack **Provider** background inbox refresh, at most once a minute per Slack **Account**, ordered by `updated` newest first, remainder on the next minute. Cached preview and unread stay until replaced.
- Direct unread and latest: `conversations.info` (`unread_count_display`, `latest` when present). Group unread: `conversations.info` `last_read`, then `conversations.history` newest-first, skip own user id, stop at `last_read` or 99. All-zero `last_read` counts up to 99. Latest line: last chat text; file without text → «Datei» / «File»; skip join/leave subtypes.
- After enrichment, drop a Slack **Conversation** with no chat line and unread zero; persist that drop in the existing **Conversation** cache.
- Activity for the 183-day window: Slack `updated` as epoch seconds, same window as other **Conversation**s (ADR-0033). Missing timestamp keeps the row.
- Open stream: latest fifty `conversations.history` lines, reversed to oldest first. Map `user` through the name cache; `from_self` against the stored Slack user id; bot line without user uses message `username` or «Bot» / «Bot». File without text → «Datei» / «File». Keep fenced-code splitting.
- Slack mark-read: on failure, still open the stream, leave unread unchanged, show the Slack sentence. Other **Provider**s open the stream too: their mark read runs in the background, and a failure is logged and shows nothing ([ADR-0038](../../adr/0038-chat-actions-through-one-background-pair.md)). Successful Slack mark still zeros unread.
- Open Slack **Conversation**: background refresh of the latest fifty lines on the one-minute cadence. No older-page control in this spec.
- Background inbox refresh in this spec is Slack only. Matrix, Talk, and IPC plugins stay on the current path.
- List, open, send, mark-read, `auth.test`, and enrichment must not run on the **Hub** UI tick or a click callback; the **Hub** starts background work and applies the finished result later.
- User-visible Slack failures use catalog sentences in the active **InterfaceLanguage**, never raw Slack payloads. German copy uses Swiss spelling.
- No glossary change. No new ADR. A private Slack channel stays a Group **Conversation**, not a **Channel**.

## Testing Decisions

A good test observes external behaviour at a named seam: list titles, rails, badges, latest lines, open lines, errors, keyring vs config. It does not assert HTTP client internals or GPUI pixels.

1. **Hub seam (primary):** `HubController` with a fake Slack **Provider** or a mock-backed live **Provider**. Covers paste and reauth identity, token-type refusal, Offline restore, duplicate refusal, **Chats** vs **Gruppen** membership, **Context** filter, cache keep on list error, Slack sentences on the list, open despite Slack mark failure with badge kept, other **Provider**s unchanged on mark failure, send failure keeps the list, empty-row drop after enrichment, 183-day window on Slack `updated`. A visible control (connect label, scope hint) is not closed by a controller-only test.
2. **Slack Provider seam:** mock HTTP. Covers `auth.test` user id required, `users.conversations` paging, `users.list` paging, Direct and MPIM titles, Direct unread from `conversations.info`, Group unread from `last_read` and history, latest-line rules, history sender / `from_self` / bot / file placeholder, mark-read request.

Prior art: Slack Hub fakes and mock HTTP in the existing Slack crate tests, Matrix Settings keyring tests, Teams background inbox refresh begin/take.

CI stays on fakes and mock HTTP. Live Slack is the owner check, not a CI gate.

## Out of Scope

- Public Slack channels, channel directory, join, Slack Connect as a product surface.
- Socket Mode and Events API push.
- Replies, edits, deletes, reactions, file upload, file download, file preview.
- Huddles and Slack Calls.
- Token rotation, refresh tokens, and `xoxe.xoxp-` **Session**s.
- Loading older than the latest fifty lines.
- **Avatar**s for Slack **Participant**s (Avatars wave 2).
- Background inbox refresh for Matrix, Talk, and IPC plugins.
- Changing mark-read-on-open for non-Slack **Provider**s.
- Command-palette search changes; autonomous send.

## Further Notes

- Glossary: **Account**, **Hub**, **Provider**, **Session**, **Conversation**, **Participant**, **Context**, **Settings**, **InterfaceLanguage**, **CodeBlock**, **Channel** (Teams Org only).
- Live defect that motivated this spec: a configured Slack **Account** with an App-Level token and a channel id stored as user id; cached Slack **Conversation** count zero.
- Owner check after the tickets: reconnect that **Account** with a classic user token, **Context** All or Personal, IMs on **Chats**, private Slack channels on **Gruppen**.
