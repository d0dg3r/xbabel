# Feature Spec: Teams Page Bridge

**Status:** ready-for-agent

## Problem Statement

Chats stays empty after a Teams **Session** is signed in. The Hub already asks the page for `xbabel.listConversations`, `xbabel.latestMessages`, `xbabel.sendText`, `xbabel.markRead`, `xbabel.presence`, and `xbabel.call`. A normal Teams page does not define those functions, so refresh cannot fill the local cache.

## Solution

After a Teams **Session** is signed in, the Hub installs a page bridge in that Chromium page. The bridge implements the existing `xbabel.*` calls by reading and driving the Teams client that is already running. The Hub list, thread, and call controls stay as they are. Tokens stay in the page.

## User Stories

1. As a user, I want a signed-in Teams **Session** to fill the Chats list, so that I see conversations without a second client.
2. As a user, I want 1:1 and group chats from that **Session** in the list, so that the inbox matches Teams chat.
3. As a user, I want muted chats in that same list, so that a muted conversation is not hidden.
4. As a user, I want channels and meeting chats left out, so that the inbox stays **Conversation**s only.
5. As a user, I want each row to carry a stable conversation id, a title, an unread count, and the latest line, so that the existing cache and badges work.
6. As a user, I want the list to include chats that are not currently painted in the rail, so that a short window does not drop the rest of the inbox.
7. As a user, I want opening a **Conversation** to return the latest page of plain-text lines, so that the thread in the Hub matches the open Teams chat.
8. As a user, I want to send plain text through the bridge, so that Senden reaches the Teams conversation.
9. As a user, I want a failed send to report an error and not claim success, so that the Hub can keep the draft behavior it already has.
10. As a user, I want opening a **Conversation** to mark it read in Teams, so that the unread badge clears.
11. As a user, I want account presence from the page, so that the **Account** presence updates while the **Session** is up.
12. As a user, I want per-conversation presence when the page has it, so that a row can show that person.
13. As a user, I want an Org 1:1 call placed through the bridge to report dialing until the page reports connected, so that the Hub call state stays honest.
14. As a user, I want answer, reject, and hangup to drive the **Call** in that **Session**, so that the banner buttons work on a real page.
15. As a user, I want local microphone mute and unmute while connected, so that Stumm controls my mic.
16. As a user, I want the bridge to do nothing until the **Session** is signed in, so that a login page does not look like an empty inbox.
17. As a user, I want a second refresh to see the same bridge, so that a poll does not depend on a one-time console paste.
18. As a user, I want Personal and Org **Session**s to get the same bridge, so that both accounts can list chats.
19. As a user, I want meeting navigation to keep using `Page.navigate`, so that join and leave do not depend on the bridge.
20. As a user, I want no tokens written to config, logs, or SQLite, so that the zero-token rule still holds.

## Implementation Decisions

- **Same contract:** The Hub adapter keeps evaluating `xbabel.listConversations()`, `xbabel.presence()`, `xbabel.latestMessages(id)`, `xbabel.sendText(id, text)`, `xbabel.markRead(id)`, and `xbabel.call(action, id?)`. The bridge returns the shapes that parser already accepts: `conversations[]` with `id`, `kind` (`direct`, `group`, `bot`, `channel`, `meeting_chat`), `title`, `unread`, `latest_line`, optional `presence`; messages as `{id, body}[]`; send and mark-read as `{ok:true}` or `{ok:false, error}`; presence as `available`, `busy`, `in_call`, `away`, or `offline`; call state as `ringing_incoming`, `dialing`, `connected`, or `ended`.
- **Where it lives:** The bridge is a script evaluated in the signed-in Teams page over CDP. It assigns `window.xbabel`. It is installed again if a later evaluation finds `window.xbabel` missing. Login and loading pages are not installed.
- **Service bag:** Spike C found the bag at `window.msTeamsCalling` as a `WeakRef` per account. `deref()` exposes `presenceService.getPresence`, `messageService.createMessage`, `messageFetchService.getLastMessage`, `callingService.startCall`, `callingService.acceptCall`, `callingService.leaveCall`, and `activeCallsService.getActiveCalls`. Minified constructor names are not part of the contract. If `deref()` is null, the bridge returns a failed command instead of inventing rows.
- **List source:** The rendered rail `[data-tid="simple-collab-dnd-rail"]` is proven. `data-item-type` `chat` and `muted-chat` map to stored **Conversation**s. `channel` and other non-chat types map to kinds the Hub already drops, or are omitted. Conversation ids come from the attribute that holds the thread id, not from a chat row's element id. `conversationsStore` has no list-all method; its Apollo cache is not the chat list. If the rail is virtualized, the bridge scrolls or reads the backing collection until the visible type counts are no longer the only source. A list that only contains painted rows is not done.
- **Send and history:** Send goes through `messageService.createMessage` for that conversation id. History goes through `messageFetchService`. The compose box and the send button are the fallback if the service call cannot be formed. The bridge does not click send during tests.
- **Calls:** Place uses `callingService.startCall` for a 1:1 conversation. Answer uses `acceptCall`. Hangup uses `leaveCall`. State uses `activeCallsService`. Reject is not a named `callingService` method in the probe; the bridge uses the incoming-call dismiss path only after a loopback fixture shows it ends the ring. Until that fixture exists, reject returns `{state}` only when the page reports the ring ended, otherwise a failed command.
- **Local mute:** `callMuteService` mutes other participants. Local mute uses the in-page microphone control (`[data-tid="toggle-mute"]` and the existing mute labels) until a self-mute method is confirmed. Unmute is the same control.
- **Secrets:** The bridge never reads token values out to the Hub. Graph calendar token install stays the existing CDP path and still stores only in `SecretStore`.

## Testing Decisions

Tests stay headless. They do not open Chromium, do not parse a live Teams page, and do not store tokens.

One seam: a pure bridge evaluated against a fixture page. The fixture exposes a `msTeamsCalling` `WeakRef`, a rail with chat, muted-chat, and channel rows, and stubs for presence, messages, send, and call. The bridge's return values are fed through the existing Teams parsers. Prior art is the loopback CDP test that already asserts the `xbabel.*` expressions and the parsed list, messages, and call states. That loopback test stays the adapter contract. The new test proves the page side produces those values, including dropping channels, keeping muted chats, failing closed when `deref()` is null, and not treating a chat row's element id as the conversation id.

## Out of Scope

- Changing Hub call banners, borrow, or the SQLite cache.
- Native WebRTC, SIP, tray, and hotkeys.
- Teams channels, meeting chats, attachments, reactions, and edits.
- Group calls, PSTN, and camera toggle.
- Scraping message text into logs or the repository.
- Pinning minified webpack module ids.

## Further Notes

- Spike C (`spikes/teams-page-bridge`) is the evidence for the service bag and the rail. It was run against one signed-in Org session and did not send or place a call.
- ADR-0006 stays the architecture: the **Session** owns media and traffic. ADR-0004 still forbids Teams tokens on plain disk.
- Tickets are not cut yet. The first slice is the list and presence bridge behind the fixture seam. Send, mark-read, and call actions follow only after that slice is green.
