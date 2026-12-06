# Feature Spec: Teams-Parität

**Status:** done

## Problem Statement

Ein **Direct** zeigt den eigenen Namen, wenn die letzte Nachricht von mir ist («Jo Example» statt «Daniel Däschle»). **Presence** fehlt oder bleibt stehen, Senden und Gelesen erreichen Teams nicht zuverlässig, und ältere Nachrichten, Bearbeiten, Reaktionen, Profilbilder, Pins und der Personal-**Account** bleiben hinter dem, was die eingebaute chatsvc-Bibliothek schon kann.

## Solution

Der Titel eines **Direct** ist immer der Name des anderen **Participant**. Die Vorschau kennzeichnet die eigene letzte Zeile mit «Du:». Gelesen und Senden gehen über denselben Live-Transport. **Presence** wird für die sichtbaren Zeilen abonniert und nach Ablauf neu geholt. Verlauf, Bearbeiten, Reaktionen, Tippen, Lesebestätigungen, Antworten, Erwähnungen, Bilder, GIFs, Link-Vorschau, Profilbilder, Pins, Stumm und Ausblenden nutzen die vorhandene chatsvc-Bibliothek. Personal schliesst die Stufen, die dort schon erforscht sind.

## User Stories

1. As a user, I want a Teams **Direct** to show the other **Participant** name, so that my own last message does not rename the **Conversation**.
2. As a user, I want the same rule on a Personal **Account**, so that a consumer **Direct** does not show me.
3. As a user, I want an untitled **Group** to list the other members, so that the row is not blank.
4. As a user, I want the list preview to start with «Du:» when I sent the last line, so that I can tell my line from theirs.
5. As a user, I want opening a **Conversation** to mark it read on the server, so that Teams itself drops the unread count.
6. As a user, I want a failed send to keep the draft and show the error, so that the text is not lost.
7. As a user, I want **Presence** of the visible **Direct** rows to update while I look at the list, so that Available and Away are not a one-shot.
8. As a user, I want a stale **Presence** to be fetched again, so that a quiet **Conversation** does not stay wrong.
9. As a user, I want the status word to prefer the activity («Im Call», away note) over the plain availability.
10. As a user, I want my Personal **Account** **Presence** as well, so that the account is not stuck on NotResearched.
11. As a user, I want to load older messages in the open **Conversation**, so that history is not only the latest page.
12. As a user, I want a Personal **Conversation** to refresh while the **Hub** stays open, so that new lines appear without a restart.
13. As a user, I want a desktop notice for a new Personal message, so that it is not silent.
14. As a user, I want edit and delete to reach Teams, so that the change is not only local.
15. As a user, I want reactions, typing, and read receipts to reach Teams.
16. As a user, I want to reply with a quote and to send a mention on an Org **Conversation**.
17. As a user, I want images, a sent GIF, and a link preview in the **Conversation**.
18. As a user, I want a profile photo on a **Direct** row, cached, so that the row is not only initials.
19. As a user, I want pinned, muted, and hidden **Conversation**s to follow Teams.
20. As a user, I want Personal edit, delete, react, typing, and read to work where the library already knows the call.

## Implementation Decisions

- Titles come from the other **Participant**, resolved by profile fetch from the roster id or the member MRI. The last-message display name is used only when that sender is not the signed-in user.
- List preview prefix «Du:» / «You:» follows **InterfaceLanguage** and is a Hub concern.
- Live Org send and mark-read share the paging transport already attached after the first page.
- **Presence** subscribe uses the existing lookup client against the realtime endpoint, for visible **Direct** rows, renewed on a half-hour cadence. Refresh is one minute without a live update and five minutes with one.
- Stored participant ids and realtime user ids share one key: strip the org prefix, keep a live MRI whole.
- Older messages use the chatsvc backward page. Personal refresh reuses the CSA update poll on a short interval.
- Edit, delete, react, typing, receipts, quote, and mention call the chatsvc helpers through the **ChatProvider**, not an in-memory stand-in, whenever a live transport exists.
- Images are a message part. Profile photos come from Graph and are cached for seven days, exposed as the conversation image the Hub already asks for.
- Pins, mute, and hide use the chatsvc pin and conversation-property calls.
- Personal operations that the library still marks unresearched stay a visible gate. Operations the library already implements are wired.
- No new presence protocol. No app-shell copy. No secret on disk.

## Testing Decisions

- One failing test per observable behaviour, then the smallest change that turns it green.
- Provider behaviour is tested on `TeamsOrgLibraryChat` / `TeamsPersonalLibraryChat` with a canned transport.
- Hub behaviour (preview prefix, draft kept on send failure, older-page control, notice) is tested on `HubController`.
- A checkbox that names the Hub is not closed by a Provider-only test.

## Out of Scope

- Inventing a presence protocol.
- Copilot, recap, and translate.
- Copying the sibling application shell.
- The pre-existing quality-gate failures outside this work.

## Further Notes

The vendored chatsvc tree already contains the HTTP helpers. This spec wires them into the Teams providers and the Hub.
