# Bounded Conversation List Archive

**Partly replaced by [ADR-0033](0033-conversation-list-follows-the-teams-web-window.md):** the walk still runs, but the list no longer keeps every older chat. A **Conversation** outside the Teams web window, or one the **Provider** no longer lists, leaves the list and the cache.

The Chats **Conversation** list keeps Direct, group, bot, and meeting chats. A meeting row is marked «Meeting». Channels stay in their own list. Org sync shows the newest page immediately, then follows `backwardLink` one page at a time until the link is empty or repeats, including past the old five-page cap. While those pages are still arriving the list says older chats are loading. A later refresh updates the newest page and keeps the older chats already walked. Personal keeps the single CSA snapshot, meeting rows included. Direct rows show the other **Participant**'s email when known (Org via batched short-profile from peer MRI, Personal from CSA members), cached on the summary; the **Account** badge stays the user's own identity.

## Considered Options

- **Stop after five pages**: rejected — older Org chats the user expects after sync never appear.
- **Stay on first page only**: rejected — same gap.
- **Title-only rows with Account badge**: rejected — two Direct **Participant**s with the same display name on one **Account** cannot be told apart; the badge names the wrong party.
- **Put MRI or a «no address» placeholder on the row**: rejected — noisy and invents identity the Provider did not resolve.

## Consequences

- The first Org sync shows the newest page, then one older page arrives at a time. After that walk, a refresh updates the newest page and keeps the older chats. Providers that do not sync older pages keep «Weitere laden…», capped at five pages.
- Meeting chats are stored. Channels are not.
- Org list enrichment depends on profile batching; missing profiles leave the email line off (honest empty), never a fabricated address.
- Spec: `docs/specs/conversation-list-archive/spec.md`.
