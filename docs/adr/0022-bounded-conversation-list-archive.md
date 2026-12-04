# Bounded Conversation List Archive

The Chats **Conversation** list is a bounded archive, not a full Teams import: Org sync loads one page, «Weitere laden…» follows older pages per **Account** up to five pages of fifty, and Personal keeps a single CSA snapshot. Direct rows show the other **Participant**'s email when known (Org via batched short-profile from peer MRI, Personal from CSA members), cached on the summary; the **Account** badge stays the user's own identity.

## Considered Options

- **Full sync of every Org page on every refresh**: rejected — slow cold start, unbounded cache growth, and a false «complete archive» promise the **Hub** is not trying to be.
- **Stay on first page only (status quo)**: rejected — older Directs and groups the user expects after «sync» never appear.
- **Title-only rows with Account badge**: rejected — two Direct **Participant**s with the same display name on one **Account** cannot be told apart; the badge names the wrong party.
- **Put MRI or a «no address» placeholder on the row**: rejected — noisy and invents identity the Provider did not resolve.

## Consequences

- Load-more and page cursors are per **Account**; refresh resets depth to page 1.
- After the cap, the Hub hides load-more even if Teams still has older Conversations.
- Org list enrichment depends on profile batching; missing profiles leave the email line off (honest empty), never a fabricated address.
- Spec: `docs/specs/conversation-list-archive/spec.md`.
