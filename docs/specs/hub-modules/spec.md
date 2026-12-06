# Feature Spec: Five Hub Modules

**Status:** ready-for-agent

## Problem Statement

A **Call**, an address-book write, a people search, and an open **Conversation** or **Channel** all live on one Hub. Changing one of them means learning the others. Two ways of ending a **Call** already disagree, so a **MeetingStage** can keep an incoming **Call** after the remote side has ended it. The people field on Chats, Calls, and the cockpit can search twice. The shell still counts archive pages that belong to Teams.

## Solution

Five modules own that state. The Hub calls them. What the user sees stays, except the **Call** ends one way. Hangup and a remote end clear the same things, including an incoming **Call** that arrived while a **MeetingStage** had borrowed the **Session**. People search on Chats, Calls, and the cockpit is one text. Org still walks older **Conversation**s by itself. «Weitere laden…» stays for a provider that does not. The governing decision is [ADR-0030](../../adr/0030-five-hub-modules-own-their-state.md).

## User Stories

### Call

1. As a user, I want hangup and a remote end to leave the **Call** the same way, so that a **MeetingStage** does not keep an incoming **Call** after it has ended.
2. As a user, I want an incoming **Call** that arrives while a **MeetingStage** has borrowed the **Session** to stay quiet, so that the stage is not interrupted by a banner or a sound.
3. As a user, I want that quiet incoming **Call** to clear when the ring ends, when I hang up, or when the remote side ends it, so that the stage does not show a call that is over.
4. As a user, I want the **Session** to return to the Teams client after the **Call** when the stage had not borrowed it, so that chat works again.
5. As a user, I want the Hub window to come back after the **Call** the way it does today, so that ending a call does not hide the Hub.
6. As a user, I want my **Presence** from before the **Call** to return when the **Call** ends, so that InCall does not stick.
7. As a user, I want a **Call** to start once on the saved **HubCallDevices**, so that the headset I saved is the one that is used.
8. As a user, I want a microphone, speaker, or camera choice during the **Call** to last for that **Call** only, so that **Settings** still shows the saved devices.
9. As a user, I want a **MeetingStage** to keep the provider's own devices, so that Meet, Zoom, and Jitsi do not take **HubCallDevices**.
10. As a user, I want a finished **Call** to appear once in call history whether I hung up or the remote side ended it, so that the book is not missing a row.
11. As a user, I want the history filter to keep working after that row is written, so that open and finished rows stay as they are.
12. As a user, I want placing a **Call** from an open **Conversation** to stay unavailable when that **Account** is busy, when its **Session** is not the Teams client, when a Teams Org **Conversation** is not a Direct or a Group, or when a Teams Personal **Conversation** is not a Direct whose audio path is ready, so that those **Conversation**s still cannot be called.
13. As a user, I want a **Person** path to offer audio when the **Account** is Teams Org or Teams Personal, and video when it is Teams Org or a Teams Personal **Account** whose audio path is ready, so that the card does not gain or lose buttons.
14. As a user, I want the dial field to place a **Call** only when that **Account** has a live call provider and its **Session** is the Teams client, with Teams Org always able and Teams Personal only when audio is ready, so that dialling does not follow the card's rule.
15. As a user, I want the person card, the dial field, the cockpit, and the people search to place, answer, reject, and hang up through that one **Call**, so that one of them cannot drift.
16. As a user, I want the tray, the hotkeys, and the **Presence** picker to keep working during a **Call**, so that this split does not remove them.

### Address book

17. As a user, I want to create, replace, add, remove, and reconcile one **AddressBookSource** the way I can today, so that Graph, Google People, and CardDAV still change only when I ask.
18. As a user, I want a write to use the **Person** the Hub already has, so that I do not type her name, emails, and phones a second time.
19. As a user, I want a switched-off **AddressBookSource** to refuse the write, so that a disabled book is not a target.
20. As a user, I want a failed source to leave the local **Person** in place, to name that source, and to keep sources that already succeeded, so that one down book does not undo the others.
21. As a user, I want saving a **DirectoryPerson** to stay local, so that the save still does not create an **AddressBookSource** entry.
22. As a user, I want search, opening a **Conversation**, and placing a **Call** to leave every **AddressBookSource** as it is, so that using someone is not writing a book.
23. As a user, I want an **Account** to be kept when I save a **DirectoryPerson** onto a **Person**, or when chat or a **Call** uses that **Account** for a **Person** who already exists, so that she stays in that **Account**'s **Context**.
24. As a user, I want search alone not to keep an **Account**, so that looking is not saving.
25. As a user, I want mail on the person card to stay read-only, so that this split does not turn the card into a mail client.

### Search

26. As a user, I want **Personen** to keep its own search text, so that typing there does not fill **Neuer Chat** or the shared field.
27. As a user, I want **Neuer Chat** to keep its own search text, so that starting a 1:1 does not change **Personen** or Calls.
28. As a user, I want Chats, Calls, and the cockpit to share one search text, so that moving among those three keeps what I typed.
29. As a user, I want that shared field to search once per change of text, so that focus does not run a second search behind it.
30. As a user, I want the shared field to show chat, audio, video, and SIP paths, and no «Hinzufügen», so that Calls does not become **Personen**.
31. As a user, I want a click on a shared-field row to run only when that row has one path, so that several paths still wait for a button.
32. As a user, I want a shared-field path not to open the person card and not to add a **Person**, so that the field stays a way to reach someone.
33. As a user, I want **Personen** to keep «Hinzufügen» when the email is not already a **Person**, so that I can still save a directory hit into a book.
34. As a user, I want a directory failure on **Personen** to leave the **Person** list in place and show the error, so that a down directory does not wipe the book.
35. As a user, I want **Neuer Chat** to stay chat-only, so that it does not offer a **Call**, a SIP path, or «Hinzufügen».
36. As a user, I want **Neuer Chat** to run the row when one path exists, and to wait for a button when several exist, so that starting a 1:1 stays as it is.
37. As a user, I want a **DirectoryPerson** whose email matches a visible **Person** to be one row, so that one human is not listed twice.
38. As a user, I want each search to follow the active **Context**, so that Work and Personal stay apart.
39. As a user, I want the people field to stay on Chats and on Calls, so that both icons still search.

### Conversation stream

40. As a user, I want Chats, Groups, and Channels to stay three rail icons, so that a Direct, a Group, a **MeetingChat**, and a **Channel** do not collapse into one list.
41. As a user, I want each of those icons to remember its own open **Conversation** or **Channel** and its own filter, so that switching icons does not show another icon's stream.
42. As a user, I want a **Context** change to hide rows and to keep the remembered open, so that the open stream returns when its row is visible again.
43. As a user, I want the open stream to show one title, the messages, and each **CodeBlock** in place, so that the shell does not assemble those pieces itself.
44. As a user, I want one send from the composer, so that a **Conversation** and a **Channel** do not take two attempts.
45. As a user, I want reactions, a GIF, a scheduled message, typing, and a read receipt to keep working, so that those message actions survive the split.
46. As a user, I want images on the open stream to appear without a separate fetch step I can see, so that media is part of the stream.
47. As a user, I want **Today** to list unread **Conversation**s only, and a row to open the icon that owns it, so that a Group or a **MeetingChat** opens Groups and a Direct opens Chats.
48. As a user, I want the rail badge to be the unread sum of that icon's rows in the active **Context**, so that the badge still matches the list.
49. As a user, I want the one-second refresh to update the conversation list and the active search, so that I do not press a button to see new rows.
50. As a user, I want the tray's unread count to keep adding **Conversation**s and **Channel**s, so that the tray still sees both.

### Archive lines

51. As a user, I want Chats and Groups to say «Ältere Chats werden geladen…» while a Teams Org list is still walking older pages, so that I can tell the list is unfinished.
52. As a user, I want Channels to show neither that line nor «Weitere laden…», so that a **Channel** list is not a **Conversation** archive.
53. As a user, I want the first Org sync to show the newest page immediately, then older pages one at a time, past the old five-page cap, so that older Org chats still arrive.
54. As a user, I want a later refresh to update the newest page and keep the older chats already walked, so that a refresh does not drop history.
55. As a user, I want Teams Personal to keep its single snapshot, so that Personal does not pretend to walk older pages.
56. As a user, I want «Weitere laden…» on a provider that has older pages and does not walk them, capped at five pages, so that those lists can grow without an Org walk.
57. As a user, I want Slack, Matrix, Talk, and an IPC plugin to stay one shot when they have no older pages, so that they do not gain a false archive.
58. As a user, I want load-more and the loading line to work without me choosing a page number, so that paging stays with the provider.

## Implementation Decisions

- **Five modules, one Hub.** The modules own their state in the Hub crate. The Hub calls them. No new crate. The order is **Call**, address book, search, the **ChatProvider** walk, then the stream. Each later module calls the earlier one.
- **Call.** One end sequence clears the same fields on hangup and on a remote end, including the flag a **MeetingStage** reads. **Session** use, the window after the **Call**, and the **Presence** saved around the banner move with that sequence. The three place checks stay three different checks. The saved **HubCallDevices** card stays outside. The **Call** applies them once and owns the in-call choice. A **MeetingStage** is not a **Call**.
- **History.** The end sequence records one finished row. The history module owns the book and the filter. It does not clear **Call** fields.
- **Address book.** The module owns explicit writes, the local **DirectoryPerson** save, and kept **Account**s. It reads the **Person**. Callers do not copy her name, emails, and phones back in. `PersonMailIndex` stays the merge implementation in the core crate. **Call**, stream, and search report that an **Account** was used. They do not hold the map. [ADR-0028](../../adr/0028-explicit-address-book-writes.md) still forbids a write on search, save, open, or place, and still forbids a background reconcile.
- **Search.** Three texts: **Personen**, **Neuer Chat**, and the field shared by Chats, Calls, and the cockpit. The old second query goes away. Row actions stay as they are today. The module calls one search and receives hits. Directory `begin`/`take` stays inside the Teams adapters. A used **Account** is reported to the address-book module.
- **ChatProvider.** The existing contract stays the one seam. The Hub asks for the conversation list, the open stream, and load-more. It does not pass a page number. Teams Org walks `backwardLink`, media, and directory polls inside the Teams adapter. Slack, Matrix, Talk, and IPC stay one-shot. Reactions, GIF, scheduled messages, typing, and read receipts stay on the contract. [ADR-0005](../../adr/0005-provider-contracts-and-ipc-plugins.md) stays.
- **Stream.** The module owns the three remembered opens and the three filters. The Hub passes the active rail icon and the active **Context**. Paint receives one prepared stream, **CodeBlock**s already placed, and one send. **Today** asks for unread rows and for the icon that owns a row. The one-second tick stays on the Hub and calls refresh on the stream and on search.
- **Archive lines.** «Ältere Chats werden geladen…» is a fact of the stream while an Org walk is in progress, on Chats and Groups only. «Weitere laden…» is the capped action for a provider that does not walk. [ADR-0022](../../adr/0022-bounded-conversation-list-archive.md) and the rail decision in [ADR-0029](../../adr/0029-chats-groups-and-channels-rail.md) stay.
- **Callers that stay on the Hub.** The tray, the hotkeys, and the **Presence** picker read the **Call** and the stream. They are not a sixth module. [ADR-0003](../../adr/0003-hybrid-calling-and-meeting-stage.md) stays. The device decision in [ADR-0029](../../adr/0029-computer-lists-call-devices.md) stays.

## Testing Decisions

A good test asserts an outcome through the seam that owns it. It does not assert page numbers, a public merge index, or which helper ran. When a module test covers the outcome, the old Hub test of that same outcome goes away.

- **Call seam.** End sequence, the three place checks, and the one-shot apply of saved **HubCallDevices**. The history seam asserts the book and the filter only.
- **Address-book seam.** Create, replace, add, remove, reconcile, the local **DirectoryPerson** save, and kept **Account**s. The core person-mail tests stay the merge seam.
- **Search seam.** The three texts, the row actions, and one search returning hits.
- **ChatProvider seam.** The conversation list, the open stream, and load-more. The Teams adapter tests own the walk. A Hub test does not pass a page number. Slack, Matrix, Talk, and IPC stay covered as one-shot adapters.
- **Stream seam.** The prepared stream, one send, the three memories, and the two archive lines as facts.
- **Hub caller seam.** **Today** opens the owning icon, the rail sums the unread the stream reports, a **MeetingStage** reads the flag, **Settings** stores **HubCallDevices**, the composer calls the one send, and the tick calls refresh. A story that names a visible control («Weitere laden…», «Hinzufügen», the people field) is green only when the shell view and the shell loop call the module. A headless module test does not close that story.

Prior art is the existing Hub tests for chat, people, call history, and call devices, the core person-mail tests, and the Teams Org chat tests. Those Hub tests move to the seam above when they assert the same outcome. They stay on the Hub when they only prove a caller used the module.

## Out of Scope

- A new crate, a new glossary term, or a sixth module for the tray, the hotkeys, or the **Presence** picker.
- Folding call history or **HubCallDevices** into the **Call**, or folding a **MeetingStage** into the **Call**.
- Collapsing the three place checks into one check.
- One search text for **Personen**, **Neuer Chat**, and the shared field.
- Changing [ADR-0022](../../adr/0022-bounded-conversation-list-archive.md), the rail split, or the device list.
- Dropping reactions, GIF, scheduled messages, typing, or read receipts from **ChatProvider**.
- Sending mail, sending a **DraftProposal** without Accept, or writing tokens to plain disk.
- Changing **DeviceCheck**. It stays a check of the saved devices, not a **Call**.

## Further Notes

Build in the dependency order. The stream is last because it calls the **Call** and the **ChatProvider** only after those seams exist. The address-book module exists before search, because search reports a kept **Account** instead of holding the map.

No prototype. The behavior above is the behavior the Hub already has, plus one end sequence where hangup and a remote end already disagree.
