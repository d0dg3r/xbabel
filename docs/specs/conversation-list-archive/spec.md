# Feature Spec: Conversation List Archive & Direct Identity

**Status:** done. Stories 5, 7, and 11 are superseded by ADR-0022: Org sync follows every older page, a refresh keeps walking those pages, and meeting chats stay in the list. Channels stay out.

## Problem Statement

With two Teams **Account**s signed in, the Chats list only shows the first Org page of **Conversation**s, so older Direct and group chats never appear even though the **Session** is live and «sync» feels complete. Rows show only a display title and the user's own **Account** badge, so two Direct **Participant**s with the same name cannot be told apart — the other party's email never appears on the row, including on **Today**'s unread column.

## Solution

Treat the Chats **Conversation** list as a **bounded archive**: Org loads page 1 on sync, then «Weitere laden…» follows older pages per **Account** up to a fixed cap; Personal keeps a honest single CSA snapshot. Each Direct row (Chats and **Today** unread) shows the other **Participant**'s email under the title when known — resolved for Org via a profile batch from peer MRI, for Personal from CSA member email — and caches that email with the summary. The **Account** badge remains the user's own **Account**.

## User Stories

1. As a user, I want Org **Conversation** sync to load the first page of Direct, group, and bot chats, so that Chats opens quickly with recent Conversations.
2. As a user, I want a «Weitere laden…» control when an Org **Account** still has an older page, so that I can pull more of my archive without leaving the **Hub**.
3. As a user, I want each «Weitere laden…» click to append the next Org page for every **Account** that still has room under its cap when **Context** is All, so that one control advances Work and Personal together without separate buttons.
4. As a user, I want «Weitere laden…» in Work or Personal **Context** to advance only **Account**s visible in that **Context**, so that a filtered inbox does not fetch hidden **Account**s.
5. As a user, I want at most five Org pages of fifty summaries per **Account**, so that the **Hub** stays a bounded archive rather than a full Teams dump.
6. As a user, I want «Weitere laden…» to disappear for an **Account** once its cap is reached or no older page remains, so that the control never promises chats the **Hub** will not load.
7. As a user, I want a manual Chats refresh to reset each **Account** to page 1 and drop previously load-more'd summaries for that refresh cycle, so that the list does not mix stale depth with a new sync.
8. As a user, I want each Teams **Account** to keep its own page cursor and cap, so that one **Account**'s archive depth does not consume the other's.
9. As a user, I want Personal **Conversation**s to appear from the single CSA updates snapshot, so that Personal stays honest when that path has no Org-style paging.
10. As a user, I want Personal not to show «Weitere laden…» solely to fake Org parity, so that I am not invited to load pages that do not exist.
11. As a user, I want Meeting chats to stay out of the **Conversation** list, so that the inbox remains Direct, group, and bot Conversations.
12. As a user, I want **Channel**s to stay in their own list beside **Conversation**s, so that this archive change does not turn channels into chat rows.
13. As a user, I want every **Conversation** row to keep showing my **Account** badge, so that I still see which of my identities owns the Conversation.
14. As a user, I want a Direct **Conversation** row to show the other **Participant**'s email under the title when that email is known, so that two people with the same display name are distinguishable.
15. As a user, I want a Direct row with no known **Participant** email to omit the address line entirely, so that the **Hub** does not invent an identifier.
16. As a user, I want group **Conversation**s to omit the address line, so that a multi-party Conversation is not forced into a single peer email.
17. As a user, I want bot **Conversation**s without an email to omit the address line, so that bots follow the same «known email only» rule.
18. As a user, I want Org Direct emails to come from a batched profile lookup of the other **Participant**'s MRI for each loaded page, so that list JSON without member emails still yields an address when the directory knows one.
19. As a user, I want that Org profile batch to exclude my own MRI for the **Account**, so that my address never appears as the counterpart on my Direct.
20. As a user, I want Personal Direct emails to come from CSA member email when present, so that Personal does not need a second profile round-trip for the common case.
21. As a user, I want the Direct **Participant** email to be stored with the cached **Conversation** summary, so that offline and cold-start lists still show the address once resolved.
22. As a user, I want **Today**'s unread Direct rows to show the same **Participant** email line as Chats when known, so that one row meaning applies on both surfaces.
23. As a user, I want **Today** unread group rows to stay without an address line, matching Chats.
24. As a user, I want the **Context** filter to keep applying to newly load-more'd **Conversation**s, so that Work never shows Personal rows and vice versa.
25. As a user, I want a failed page fetch or profile batch to keep already listed **Conversation**s and surface the error, so that a partial failure does not wipe the inbox.
26. As a user, I want unread counts and latest lines on newly loaded pages to follow the same quiet-hours badge rules as today, so that archive depth does not change notification policy.
27. As a user, I want opening a load-more'd **Conversation** to read and send the same way as a first-page one once the **Session** is up, so that older Conversations are first-class.
28. As a user, I want the command palette to keep searching only **UnifiedEvent**s, so that this feature does not expand palette search to chats.

## Implementation Decisions

- **Seams.** Hub behaviour is proven through the Hub controller and the Chats / **Today** unread surfaces. Org and Personal listing, paging cursor, cap, and Direct email enrichment are proven through the Teams library `ChatProvider` with fake transports. No new capability trait is introduced beyond extending conversation summaries and Hub list actions.
- **Summary shape.** A **Conversation** summary gains an optional Direct counterpart email (the other **Participant**'s email when known). Groups and unresolved Directs leave it empty. SQLite conversation-summary storage gains a matching optional column with a backwards-compatible default.
- **Org paging.** Org listing uses the existing chatsvc conversation pages (`pageSize` 50). Sync and refresh request only the first page URL. Load-more follows `_metadata.backwardLink` / next page URL. Hard cap: five pages per **Account** per refresh cycle. After the cap or a missing next link, the Hub hides load-more for that **Account**.
- **Hub load-more.** One «Weitere laden…» control. In **Context** All it advances every Teams **Account** that still has capacity and a next page. In Work or Personal it advances only **Account**s in that **Context**. Appended summaries merge into the cached list; they do not replace first-page rows still present.
- **Refresh.** Chats refresh clears load-more depth and re-fetches page 1 per **Account**, rewriting that **Account**'s cached summaries from the new first page (and Personal's CSA snapshot) rather than retaining prior deeper pages.
- **Org email enrichment.** For each loaded Org page, collect peer MRIs for Direct Conversations, exclude the signed-in **Account**'s own MRI, batch `UserProfiles` / short-profile fetch, and write resolved emails onto those summaries before cache upsert. Missing profiles leave the email empty.
- **Personal email.** Map CSA `members[].email` (other member) onto the Direct summary when present; no mandatory second profile API for Personal in this cut.
- **Tokens.** Profile and listing calls stay on the live **Session** transport. No Microsoft tokens or cookies are written to config, logs, or SQLite (ADR-0004 / ADR-0018).
- **Channels and meetings.** Kind filtering unchanged: Meeting chats stay out of the **Conversation** list; **Channel**s remain a separate list.

## Testing Decisions

Good tests assert observable Hub or Provider behaviour only: which summaries appear after sync and load-more, whether load-more is offered, what Direct email the row model exposes, refresh reset, and error retention of prior rows. They do not assert private chatsvc structs, DOM, or live Microsoft network.

- **Hub seam:** Headless Hub with fake `ChatProvider`s covers cached list + load-more append, refresh back to page 1, cap hiding the control, **Context** All advancing multiple **Account**s, Direct email on Chats and **Today** unread, omitted address line for groups / unknown email, and error paths that keep the list.
- **Provider seam:** Fake MessageTransport / profile answers cover Org first page only on initial list, following next page on an explicit continue up to five pages, excluding self MRI from email resolution, Personal CSA member email mapping, and summary fields including optional Direct email. Prior art: Org conversation list and Personal list/gate tests; diagnostic loops that already fail on missing next-page Directs and colliding titles without distinct visible identity.

Tests do not open a browser, write tokens to disk, or require a live Teams tenant.

## Out of Scope

- Unlimited Org paging past five pages, time-window archives, and «load everything on sync».
- Personal multi-page CSA / chatsvc archive parity.
- Showing MRI, UPN-only strings, or placeholder «Keine Adresse» when email is unknown.
- Member lists or email lists on group **Conversation** rows.
- Meeting chats in the **Conversation** inbox.
- Command-palette search over **Conversation**s.
- Changing **Channel** listing or message-body caching.
- Graph mail as the source of chat-row identity (that remains **Participant** / profile / CSA).
- Deduplicating two Directs into one row across **Account**s.

## Further Notes

- Glossary: **Conversation** rows show the owning **Account** badge and, for a Direct, the other **Participant**'s email when known. The other party is never called an **Account**.
- ADR-0022 records why the list is a bounded archive with explicit load-more and batched Org profile enrichment instead of full sync or title-only rows.
- Builds on Teams library provider listing (first-page Org + Personal CSA) without replacing ADR-0018's provider shape.
