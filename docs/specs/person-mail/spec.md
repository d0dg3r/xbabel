# Feature Spec: Person, Address Books & Mail-on-Participant

**Status:** ready-for-agent

## Problem Statement

During a chat or meeting people constantly refer to earlier email («as I wrote you…»). Today the Hub can show calendars, chats, and meetings, but not the mail exchanged with that person. The user has to leave xbabel, hunt the right mailbox, and hope the address matches the Teams or Meet identity. Multiple address books stay siloed, so the same human appears as different names without a shared mail history.

## Solution

Introduce **Person** as the merged identity built from synced **AddressBookSource**s and known emails. From a 1:1 **Conversation**, **Call**, or **MeetingStage** **Participant**, open a person sheet that lists the **MailMessage**s exchanged with that **Person** (flat chronology, **Context** badges). **MailSource**s dock onto existing Google and Teams/Graph **Account**s, sync read-only into a local cache (default 24 months of metadata/snippet, body on open). No Mail rail, no full inbox client (ADR-0007).

## User Stories

1. As a user, I want a **Participant** in a 1:1 **Conversation** to open a **Person** sheet, so that I stay in the Hub when someone mentions an earlier email.
2. As a user, I want a **Participant** on an active **Call** to open the same **Person** sheet, so that call context and mail history sit together.
3. As a user, I want a **Participant** on a **MeetingStage** to open the same **Person** sheet, so that «that email» in a meeting is one click away.
4. As a user, I want the sheet to list **MailMessage**s in flat newest-first order with subject, date, snippet, and **Context** badge, so that I can scan history quickly.
5. As a user, I want opening a list row to show the **MailMessage** body, so that I can read the mail without leaving the Hub.
6. As a user, I want attachment name, size, and type on an opened **MailMessage**, so that I know files exist even before download is supported.
7. As a user, I want the **Context** filter (All, Work, Personal) to hide **MailMessage**s from other contexts in the sheet, so that mail matches calendar and chat filtering.
8. As a user, I want Work Graph mail and Personal Gmail to attach to the same **Person** when emails match, so that one human is not split across accounts.
9. As a user, I want **AddressBookSource** entries that share a normalized email to merge into one **Person**, so that directories unify.
10. As a user, I want display-name-only matches never to auto-merge, so that two different people with the same name stay separate.
11. As a user, I want a **MailMessage** linked to a **Person** when From, To, or Cc contains one of that **Person**'s emails, so that «exchanged with them» matches normal mail semantics.
12. As a user, I want Bcc not to drive linking in v1, so that incomplete provider data does not invent false ties.
13. As a user, I want a **Participant** without a resolvable email to see an honest empty state, so that the Hub never fakes a mail history.
14. As a user, I want to assign one email address manually to that **Person** locally, so that I can connect a chat peer to mail without editing the remote address book.
15. As a user, I want that manual assignment not written back to the **AddressBookSource**, so that Hub convenience does not mutate Outlook or Google contacts.
16. As a user, I want **AddressBookSource** and **MailSource** to attach to my existing Google and Teams/Graph **Account**s via extra consent scopes, so that I do not create a parallel «mail account».
17. As a user, I want Graph contacts and Graph mail as the first Work path, so that Org identity reuses the calendar token bridge.
18. As a user, I want Google People and Gmail as the first Personal path, so that personal mail follows the same person model.
19. As a user, I want sync to be read-only into the local cache, so that browsing history cannot send or alter remote mail.
20. As a user, I want the Hub never to mark messages read on the server, so that opening a sheet does not change Outlook or Gmail unread state.
21. As a user, I want a local «opened» affordance only, so that I can see which rows I already viewed in the Hub.
22. As a user, I want about 24 months of metadata and snippets cached per **MailSource**, so that recent history is offline-ready without mirroring the whole mailbox.
23. As a user, I want message bodies fetched when I open a row (and then cached), so that startup and sync stay light.
24. As a user, I want a way to load older than the default window later, so that deep history is opt-in rather than mandatory.
25. As a user, I want no mail desktop notifications in v1, so that quiet hours and notification policy stay about chat and meetings.
26. As a user, I want no Mail section in the left rail in v1, so that the Hub does not become an email client.
27. As a user, I want group **Conversation**s to require picking a **Participant** before opening a sheet, so that I do not get a merged dump of everyone's mail.
28. As a user, I want Settings to enable or disable each **AddressBookSource** and **MailSource** like calendars, so that I control what syncs.
29. As a user, I want sync errors surfaced on the person sheet or Settings without wiping the cache, so that a down mailbox does not erase history.
30. As a user, I want secrets for mail and contacts to stay in the OS keyring (or the in-memory test double), so that tokens never land on plain disk.
31. As a user, I want CardDAV address books and IMAP mailboxes deferred to later tickets in this feature line, so that Graph and Google ship first without blocking the model.
32. As a user, I want the command palette to keep searching **UnifiedEvent**s only in this feature, so that mail search does not expand keyboard scope yet.

## Implementation Decisions

- **Contracts (ADR-0005):** Add `AddressBookProvider` and `MailProvider` beside the existing capability traits. Add a local cache seam (parallel to `EventCache`) for upserting **Person** records, email aliases, and **MailMessage** metadata/snippets/bodies. Providers stay read-only for v1.
- **Domain:** Canonical types for **Person**, email identity (normalized), **AddressBookSource** / **MailSource** config kind, and **MailMessage** (subject, sent-at, snippet, from/to/cc, **Context**, attachment metadata, optional body). Merge key is normalized email only.
- **Linking:** Index **MailMessage** ↔ **Person** when From/To/Cc intersects the **Person**'s emails. One message may link to multiple **Person**s. Bcc ignored in v1.
- **Accounts:** **AddressBookSource** and **MailSource** are source rows on existing Google and Teams/Graph **Account**s (extra OAuth scopes / consent). No new account kind. CardDAV/IMAP are later source kinds on the same model.
- **Adapters:** Microsoft Graph contacts + mail for Work; Google People + Gmail for Personal. Reuse the existing Graph token path for Work and Google PKCE path for Personal; never write tokens to plain files.
- **Hub UI:** Person sheet/pane opened from 1:1 **Conversation** peer, **Call** peer, or **MeetingStage** **Participant**. Flat chronological list; body view with attachment metadata only. Manual single-email assign when unresolved. No Mail rail.
- **Sync window:** Default 24 months metadata/snippet per **MailSource**; body on open; no full-mailbox mirror; no server mark-read; no mail notifications.
- **Context:** Each **MailMessage** and source carries **Context**; Hub filter applies like calendar/chat.
- **Persistence:** SQLite cache under the existing Hub store; config.toml source toggles with `#[serde(default)]` for backwards compatibility.

## Testing Decisions

Good tests assert observable Hub and provider behavior only. They do not open a browser, hit live Graph/Gmail, or store tokens on disk.

1. **Hub seam (primary):** Headless Hub with fake `AddressBookProvider` / `MailProvider` and an in-memory person/mail cache covers: email merge into **Person**, no name-only merge, From/To/Cc linking, **Context** filter, flat ordering inside the 24-month window, sheet entry from 1:1 / **Call** / **MeetingStage** **Participant**, empty state without email, one manual local email assignment (not pushed to the fake address book), local opened state without server mark-read, attachment metadata on open, and cache retention when a provider errors.
2. **Provider seam:** Graph and Google adapters against HTTP test doubles (same style as calendar/OAuth tests) list contacts/people, return mail metadata/snippets in-window, and fetch a body on demand without launching a browser or writing secrets to files.

Prior art: calendar sync engine tests, Google PKCE provider tests, Outlook Graph calendar tests, and the headless Hub patterns used for chats/calls.

## Out of Scope

- Full email client: inbox, folder tree, compose/send, reply/forward, server-side mark-read/unread, moves, labels.
- Mail left-rail section and command-palette search over **MailMessage**s.
- Mail desktop notifications and quiet-hour mail toasts.
- Attachment download/open/inline preview.
- Thread grouping by subject / `In-Reply-To` / `References`.
- Bcc-based linking; multi-field **Person** editing beyond one manual email.
- Writing contact changes back to **AddressBookSource**s.
- CardDAV and IMAP in the first vertical slices (later tickets on the same model).
- SIP/VoIP, tray, hotkeys (Milestone 2); Slack/Matrix/IPC plugins (Milestone 3).
- Agent-authored mail **DraftProposal**s.

## Further Notes

- ADR-0007 records the carve-out from ADR-0001. ADR-0004 still forbids secrets on plain disk. ADR-0005 remains the contract boundary for new providers.
- Glossary terms: **Person**, **Participant**, **AddressBookSource**, **MailSource**, **MailMessage**.
- Suggested ticket order after `/to-tickets`: (1) domain + cache + email merge, (2) Graph address book + mail sync, (3) Google People + Gmail sync, (4) Hub person sheet from chat/call/meeting **Participant**, (5) manual email link + body open + attachment metadata polish.
