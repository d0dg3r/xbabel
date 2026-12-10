# Feature Spec: Conversation List Web Parity

**Status:** done (2026-12-10: ticket 08 passed the manual check). Ticket 08 (2026-12-10) reopened it: a freshly loaded Teams web page lists Personal chats that carry `hidden: true`, read or not, so the Personal listing no longer filters on `hidden`, and the «show again» request 08 first sent on open is removed (Teams ignored it). This supersedes the hidden rule of tickets 02 and 07. Its Provider and **Hub** slices and its manual check are done. Eight tickets under `issues/`: 01 ∥ 02 ∥ 03 ∥ 04 ∥ 05 ∥ 06 ∥ 07 ∥ 08. 05 and 06 come from the live check after 01–04 (2026-12-08); 07 is the bug of 2026-12-10 (hidden Personal chat with an unread message); 08 is its follow-up. Decisions: [ADR-0033](../../adr/0033-conversation-list-follows-the-teams-web-window.md), which replaces part of [ADR-0022](../../adr/0022-bounded-conversation-list-archive.md).

## Problem Statement

The **Hub** lists far more Teams **Conversation**s than the Teams web client. On 2026-12-07 the Org web client showed 21 chats and the **Hub** 153. A differential run of the raw chatsvc / CSA rows against the web client's chat tree explained every extra row:

| Extra rows | Cause |
|---|---|
| 118 Org | No activity in about six months. The web client's Chats section stops there. |
| 10 Org | Deleted in Teams: `clearHistoryTime` equals the last message time. The Org hidden rule ignores `clearHistoryTime`. |
| 9 Org + 2 Personal | Stale cache rows. The **Provider** no longer lists them (empty meetings, gone chats), but the store keeps them. |
| 9 Personal | Empty **MeetingChat**s (`isEmptyConversation`). Personal has no such filter. |
| 2 Personal | `hidden: true`. Personal has no hidden filter. (Read wrongly at the time: a fresh Teams web load on 2026-12-10 lists `hidden: true` rows; ticket 08.) |

## Solution

The Chats and Groups lists follow the web client (ADR-0033). The Org **Provider** reads a deleted chat as hidden. The Personal **Provider** leaves out empty chats; it keeps chats that carry `hidden: true`, as the Teams web client does (ticket 08). The **Hub** drops cached rows the **Provider** no longer lists, and hides a **Conversation** with no activity for 183 days unless it is pinned.

## User Stories

1. As a user, I want an Org chat I deleted in Teams to leave the **Hub** list, so that the **Hub** matches the web client.
2. As a user, I want a deleted chat to come back when a new message arrives, as it does in Teams.
3. ~~As a user, I want a Personal chat Teams marks hidden to stay out of the list.~~ Superseded by ticket 08: as a user, I want a Personal chat that the Teams web client lists to stay in the **Hub** list, also when its CSA row carries `hidden: true` and I have read it.
4. As a user, I want a Personal **MeetingChat** nobody ever wrote in to stay out of the list, as on Org.
5. As a user, I want a **Conversation** the **Provider** no longer lists to leave the list and the cache, so that it does not come back on the next start.
6. As a user, I want a **Conversation** with no activity for 183 days before my newest activity to leave Chats and Groups, so that the list shows what I work with now.
7. As a user, I want a pinned **Conversation** to stay listed however old it is, as Favorites do in Teams.
8. As a user, I want a **Conversation** whose activity time is not known yet to stay listed, so that a cold start does not empty the list.

## Implementation Decisions

- **Org deleted chat.** `clearHistoryTime` joins `unpinnedTime` / `historyHiddenTime` as a hide time: the row is hidden while its last message is not newer than the latest of them.
- **Personal filter.** The CSA row's `isEmptyConversation: true` leaves the Personal listing, like empty meetings already leave the Org listing. `hidden: true` is no filter: a freshly loaded Teams web page lists such rows, read or unread, quarantined or not (ticket 08, live 2026-12-10). This supersedes the hidden rule of ticket 02 (hidden leaves) and ticket 07 (hidden leaves unless `isRead: false`). xbabel sends no «show again» request for a hidden Personal row; Teams kept `hidden: true` after it.
- **Cache.** A full Personal snapshot and an Org newest page that drop a **Conversation** delete it from the store, not only from memory.
- **Pinned (Org).** `properties.favorite` or the CSA folder «Favorites», which new Teams writes instead. A failed first folder read counts as not pinned; a failed read on a later refresh keeps the last folder read.
- **Window.** 183 days between a **Conversation**'s latest message time (from its **Provider**) and the newest activity in the **Hub**; not the wall clock (ADR-0033). The **Hub** applies it in its visible **Conversation** list, beside the hidden rule, so Chats, Groups, the unread badges and **Today** read the same list. Pinned **Conversation**s and **Conversation**s without a known time are exempt.
- **No Microsoft tokens or cookies on disk** (ADR-0004 / ADR-0018). Nothing here writes new state to Teams (ticket 08 tried one write and removed it again).

## Testing Decisions

- **Provider seam:** `TeamsOrgLibraryChat` (fake chatsvc transport) for ticket 01, the Personal listing (fake CSA transport) for ticket 02.
- **Hub seam:** `HubController` with `SqliteHubStore` for ticket 03 (restart from the same store), and with the real Org **Provider** for ticket 04 (activity times far from the wall clock, so the test proves the window counts from the newest activity).
- End-to-end evidence: the differential loop from the diagnosis (raw rows vs. web client vs. **Hub** cache) goes from 150 to 0 against a live **Session**.

## Out of Scope

- Five Org **Conversation**s the web client shows but the chatsvc list does not return. That is a separate bug.
- A delete or hide action in the **Hub**.
- **Channel**s. **Today** only follows the shared visible list; it gets no rule of its own.

## Tickets

- [01 Ein in Teams gelöschter Org-Chat verlässt die Liste](issues/01-org-deleted-chat-leaves-the-list.md)
- [02 Personal lässt versteckte und leere Chats weg](issues/02-personal-hidden-and-empty-chats.md)
- [03 Der Cache vergisst, was der Provider nicht mehr liefert](issues/03-cache-drops-unlisted-conversations.md)
- [04 Chats ohne Aktivität seit 183 Tagen verlassen die Liste](issues/04-activity-window.md)
- [05 Leere Org-Chats jeder Art verlassen die Liste](issues/05-org-empty-chats-of-every-kind.md)
- [06 «Angeheftet» liest auch den Teams-Favoriten-Ordner](issues/06-org-pinned-reads-the-favorites-folder.md)
- [07 Ein versteckter Personal-Chat kommt mit einer ungelesenen Nachricht zurück](issues/07-personal-hidden-chat-returns-on-unread.md) (hidden rule superseded by 08)
- [08 The Personal list follows Teams web, which lists `hidden: true` chats](issues/08-personal-list-follows-teams-web-hidden.md)
