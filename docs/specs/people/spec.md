# Feature Spec: Personen

**Status:** done

## Problem Statement

Address books stay inside each **Account**. The **Hub** already merges them into a **Person** and can open that **Person**'s mail from a **Participant**, but there is no place to browse those people, search them together with the live directory, and start a 1:1 **Conversation** or a **Call**. The chat list shows a **DirectoryPerson** search all the time. Adding someone from that search cannot be saved, and nothing on the card can create, change, or remove an entry on an **AddressBookSource**.

## Solution

**Personen** is a **Hub** section directly after Chats. It lists merged **Person**s from the last sync and from local saves, searches **DirectoryPerson**s in the active **Context**, and opens the existing person card. From that card the user starts a 1:1 **Conversation** or a **Call** on a reachable **Account**, saves a **DirectoryPerson** locally, or explicitly writes one **AddressBookSource**. **Neuer Chat** replaces the conversation list only while starting a 1:1. The Calls search stays, and searches the same people. Writes name the sources the user picked. Search, chat, and call do not write to a source. There is no background reconcile ([ADR-0028](../../adr/0028-explicit-address-book-writes.md)).

## User Stories

### Section and list

1. As a user, I want a **Personen** section directly after Chats, so that people are a peer of Chats and Calls.
2. As a user, I want the rail shortcut for **Personen** to be 4 and Calls, Drafts, and **Settings** to become 5, 6, and 7, so that the new section has a key of its own.
3. As a user, I want the German hover name «Personen» and the English name "People", so that the label follows the active **InterfaceLanguage**.
4. As a user, I want the list on the left and the card on the right, so that choosing someone keeps me in **Personen**.
5. As a user, I want the existing **Context** filter to apply, so that I do not learn a second filter.
6. As a user, I want a **Person** to appear in every **Context** of her **AddressBookSource** entries and of her kept **Account**s, and under All, so that work and personal stay distinct without splitting one human.
7. As a user, I want opening **Personen** to show the last synced **Person**s and the locally saved ones, so that the section is usable before a new sync.
8. As a user, I want opening **Personen** not to pull Graph, Google, or CardDAV again, so that browsing does not surprise those sources.
9. As a user, I want the list sorted by display name and then by email, so that two people with the same name stay in a stable order.
10. As a user, I want a **Person** row to show the name and every email, or the phone numbers when there is no email, so that I can tell two people apart.
11. As a user, I want an empty list when the **Context** has no **Person**, so that the **Hub** does not invent people.
12. As a user, I want a switched-off **AddressBookSource** absent from «Neu», edit, remove, and reconcile, so that a source I disabled is not a write target.

### Search in Personen

13. As a user, I want **Personen** to keep its own search text, so that typing there does not fill **Neuer Chat** or Calls.
14. As a user, I want an empty search to list only the **Person**s of the active **Context**, so that I can browse the book.
15. As a user, I want typing to narrow that list and append **DirectoryPerson**s whose **Account** is in the active **Context**, so that the directory and the book are one search.
16. As a user, I want those live hits to come from Teams Org and Teams Personal, so that providers without a people search do not pretend to have one.
17. As a user, I want a directory failure to leave the **Person** list in place and to show the error on the search, so that a down directory does not wipe the book.
18. As a user, I want a **DirectoryPerson** whose email already belongs to a visible **Person** to have no second row, so that one human is one line.
19. As a user, I want that hit's **Account** to appear on her card as a chat and call path while the hit belongs to the current search, so that a newly found **Account** is reachable.
20. As a user, I want the search itself not to record that **Account**, so that looking is not saving.
21. As a user, I want a **DirectoryPerson** whose email belongs to a **Person** the filter is hiding to stay her own row, so that I can still reach her from this **Context**.
22. As a user, I want that hidden-**Person** row to offer no «Hinzufügen», so that I do not create a second **Person** for the same email.
23. As a user, I want chat or call on that row to record the **Account** on the existing **Person**, so that she becomes visible in this **Context** and the extra row disappears.
24. As a user, I want the same email from Org and Personal to stay one **Person**, so that two directories do not split one human.
25. As a user, I want the same display name with different emails to stay two **Person**s, so that name-only matches never merge.

### Local save

26. As a user, I want «Hinzufügen» on a **DirectoryPerson** who has an email and is not yet a **Person**, so that I can keep her after the search.
27. As a user, I want that save to store her name, email, the **Context** of her **Account**, and that **Account**, so that the card can chat and call her later.
28. As a user, I want the hit to stay a **DirectoryPerson**, so that the directory is not rewritten as a source entry.
29. As a user, I want that save not to write any **AddressBookSource**, so that Outlook, Google, and CardDAV change only when I say so.
30. As a user, I want no «Hinzufügen» when the email already belongs to a **Person**, so that saving does not fork her.
31. As a user, I want chat or call on a **DirectoryPerson** who is not a **Person** to open the 1:1 or place the **Call** without creating a **Person** and without recording an **Account**, so that talking is not the same as keeping her.
32. As a user, I want the mail list on the card only once she is a **Person**, so that mail stays tied to the merged identity.
33. As a user, I want a **Person** who exists only through that save to remain when the last **AddressBookSource** entry for her email is removed, so that an explicit save is an anchor of its own.
34. As a user, I want a saved **Person** and her kept **Account**s to still be there after a restart, so that local save survives leaving the **Hub**.

### Card, chat, and call

35. As a user, I want the same person card from **Personen**, a 1:1 **Conversation**, a **Call**, a **MeetingStage** **Participant**, and a click on the avatar beside a message, so that mail, chat, and call live on one card.
36. As a user, I want each chat path, call path, and phone number to be a button labeled with the **Account**'s **Hub** name or the number, so that several ways sit side by side without a dialog.
37. As a user, I want one chat path to open that 1:1 and switch to Chats, so that I land in the **Conversation**.
38. As a user, I want an existing 1:1 on that **Account** to be focused, so that a second **Conversation** is not started.
39. As a user, I want a call path to switch to Calls and place the **Call**, so that dialing leaves the people list.
40. As a user, I want audio and video buttons when the **Account** can do both, and audio only for SIP, so that the media matches the **Account**.
41. As a user, I want no chat or call button when no path exists, so that a dead action is not offered.
42. As a user, I want an **Account** that cannot place a **Call** today to show the existing unavailable message, so that Personal calling does not pretend to dial.
43. As a user, I want chat or call to record the **Account** only when the **Person** already exists, so that a path I used is there next time.
44. As a user, I want each contributing **AddressBookSource** on the card to show that source's own name, emails, and phones, so that I edit one book and not the mixture.

### Neuer Chat

45. As a user, I want the conversation list to have no permanent people search, so that the list is the **Conversation**s until I start a new one.
46. As a user, I want «Neuer Chat» / "New chat" to replace that list with a search of **Person**s and **DirectoryPerson**s in the active **Context**, so that starting a chat is a mode.
47. As a user, I want that search to keep its own text, so that it does not reuse **Personen** or Calls.
48. As a user, I want **Neuer Chat** to start a 1:1 only, so that this mode does not add a **Person**, place a **Call**, or open the person card.
49. As a user, I want one chat path to open on a click of the row and end the search, so that the obvious hit is one action.
50. As a user, I want several chat paths to ignore a row click and to open only from the path button I choose, so that an ambiguous hit does not pick an **Account** for me.
51. As a user, I want cancel to restore the conversation list and write nothing, so that backing out leaves the books alone.
52. As a user, I want **Neuer Chat** with someone who is not a **Person** to open the 1:1 without creating her, so that this mode matches the card.

### Calls search

53. As a user, I want the idle Calls side panel and the in-call cockpit to keep a people search, so that I can dial without opening **Personen**.
54. As a user, I want that search to keep its own text and to cover **Person**s and **DirectoryPerson**s in the active **Context**, so that a book number and a directory hit are both dialable.
55. As a user, I want chat and call on the hit, and no person card and no «Hinzufügen», so that Calls stays a place to reach someone.
56. As a user, I want a hit that offers chat plus audio plus video to ignore a row click, so that I choose the button.
57. As a user, I want SIP on that hit to stay audio, and a Teams **Account** that can do video to offer video, so that Calls matches the card.

### Writes

58. As a user, I want «Neu» / "New" in **Personen**, so that I can create someone who is not in a book yet.
59. As a user, I want «Neu» to take a name, at least one email, optional phones, and exactly one switched-on **AddressBookSource**, so that the new entry has a home.
60. As a user, I want that write to create the entry on that source and the **Person** locally in that source's **Context**, so that she shows up in the list.
61. As a user, I want no **Person** and no write when the email is missing, or when I cancel, so that an unfinished form changes nothing.
62. As a user, I want «Neu» to leave every other **AddressBookSource** unchanged, so that one new entry does not fan out.
63. As a user, I want to add an existing **Person** to one **AddressBookSource** that does not yet have her, so that I can put her in a second book on purpose.
64. As a user, I want to change the name, emails, and phones of one source's entry, so that I can correct that book.
65. As a user, I want that change not to push the other sources, so that one book stays mine to edit.
66. As a user, I want the merged **Person** to include that edited entry, so that the list shows the corrected emails and phones.
67. As a user, I want to remove the entry on one **AddressBookSource**, so that she can leave that book.
68. As a user, I want the **Person** to remain while another source, remaining mail, or a local save still identifies her, so that one book is not the only memory.
69. As a user, I want the **Person** to leave the list when that removed entry was her last anchor, so that an empty identity does not linger.
70. As a user, I want reconcile to copy the **Person**'s current name, emails, and phones onto the switched-on **AddressBookSource**s I select, so that those books catch up when I ask.
71. As a user, I want every source I did not select to stay as it is, so that reconcile is not a fan-out to all books.
72. As a user, I want no reconcile to run in the background, so that books change only on that action.
73. As a user, I want a source that fails to leave the local **Person** in place, to name that source in the error, and to keep writes that already succeeded, so that one down book does not undo the others.
74. As a user, I want address-book secrets to stay in the OS keyring, so that a write does not put tokens on plain disk.
75. As a user, I want «Hinzufügen», «Neu», «Neuer Chat», and cancel to follow the active **InterfaceLanguage**, so that the section matches the rest of the **Hub**.
76. As a user, I want the command palette to keep searching **UnifiedEvent**s only, so that this section does not widen palette search.

## Implementation Decisions

- **One Hub section.** **Personen** sits after Chats. Shortcuts move with it. The list and the card stay in the section until chat switches to Chats or call switches to Calls. Labels follow **InterfaceLanguage**.
- **List.** The list is the cached **Person**s of the active **Context**, including local saves and kept **Account**s, sorted by display name then email. Opening the section does not sync. A switched-off **AddressBookSource** is not a write target.
- **Three searches.** **Personen**, **Neuer Chat**, and Calls each keep their own text. **Personen** with an empty text lists **Person**s. A non-empty text also asks the existing directory search and appends **DirectoryPerson**s whose **Account** matches the **Context**. Teams Org and Teams Personal are the providers that answer. A directory error keeps the **Person** list.
- **Rows.** A **Person** row shows every email, or the phones when she has none. A **DirectoryPerson** who is not that visible **Person** shows the **Hub** label of her **Account**. A hit whose email belongs to a visible **Person** is not a second row. Its **Account** is a path on her card only while that hit is part of the current **Personen** search.
- **Kept Accounts.** An **Account** is recorded when a **DirectoryPerson** is saved onto an existing or new **Person**, or when chat or call uses that **Account** for a **Person** who already exists. Search does not record one. Chat or call on someone who is not a **Person** does not create one. The same normalized email stays one **Person**. Display name alone never merges.
- **Card.** The existing person card gains the path buttons everywhere it opens. One path runs directly. Several paths are buttons. Chat focuses an existing 1:1 on that **Account** when one exists. Call offers audio, and video when that **Account** can. SIP is audio. A path the **Account** cannot place shows the existing unavailable message. Each contributing source shows its own name, emails, and phones.
- **Neuer Chat.** It replaces the conversation list, searches **Person**s and **DirectoryPerson**s in the **Context**, and only starts a 1:1. One path opens from the row. Several paths open only from a button. Cancel restores the list. It does not write, add, call, or open the card.
- **Calls search.** The idle panel and the cockpit search the same people in the **Context** and offer chat and call on the hit. They do not open the card or add a **Person**. A hit with more than one path ignores a row click.
- **Writes (ADR-0028).** The address-book contract can create, replace, and remove one entry, identified by the **AddressBookSource** and the normalized email. The payload is the display name, the emails, and the phones. «Neu» requires an email and one switched-on source, then creates that entry and the local **Person** in the source's **Context**. Adding an existing **Person** to a source, editing one source, and removing one source are the same single-source write. Reconcile sends the merged **Person**'s name, emails, and phones to each selected switched-on source and nowhere else. Nothing writes on a timer. A failed source is reported by name. Successful sources are not rolled back. The local **Person** remains. Secrets stay in the OS keyring.
- **Anchors.** A **Person** remains while an **AddressBookSource** entry, remaining mail, or a local save still identifies her. Removing the last of those drops her from the list. There is no separate rename command. The name changes with the source entry being written.
- **Mail.** The card still shows **MailMessage** history for a **Person**. This spec does not sync, send, or mark mail.

## Testing Decisions

Good tests assert what the **Hub** and the address-book providers do. They do not open a browser, hit live Graph, Google, or CardDAV, or store tokens on disk.

1. **Hub seam (primary).** A headless **Hub** with a fake address-book provider and a fake chat provider covers the stories above: the section and its shortcuts, **Context** filtering, sort, row contents, empty list, no sync on open, the three independent search texts, directory hits and directory failure, deduped hits and the temporary path, the hidden-**Person** row, local save and its refusal to write, chat and call that do not create a **Person**, kept **Account**s, restart of a saved **Person**, path buttons, 1:1 focus, audio and video, SIP audio, the unavailable call message, **Neuer Chat** including cancel, Calls search including a row click that does nothing when several paths exist, «Neu», single-source add, edit, and remove, reconcile of only the selected sources, partial failure that names the source and keeps earlier successes, and a switched-off source that cannot be written. The fake records the source id and the name, emails, and phones of each write.
2. **Provider seam.** Graph, Google People, and CardDAV adapters, against HTTP doubles, create, replace, and delete one entry of name, emails, and phones for one **AddressBookSource**. They do not launch a browser or write secrets to files.

Prior art: the headless **Hub** tests for the person card and for **DirectoryPerson** search, and the HTTP-double tests for Graph contacts, Google People, and CardDAV.

## Out of Scope

- Street addresses, photos, birthdays, notes, and distribution lists.
- A background or continuous reconcile, and a write that runs because a search, a chat, or a call happened.
- A separate rename or delete of a **Person** other than writing or removing source entries and local anchors.
- Pushing one source's edit to sources the user did not select.
- Mail compose, a mail rail, marking mail read on the server, and command-palette search over people or **MailMessage**s.
- **Presence** on the people list, and editing **SpeedDial**.
- People search for providers that do not already offer **DirectoryPerson** search.
- Starting a group **Conversation**, or posting into a **Channel**.
- Changing which **AddressBookSource**s exist, their colors, or their on/off switch. That stays in **Settings**.

## Further Notes

- Glossary: **Person**, **DirectoryPerson**, **AddressBookSource**, **Account**, **Context**, **Conversation**, **Call**, **MeetingStage**, **Participant**, **MailMessage**, **InterfaceLanguage**, **Settings**, **UnifiedEvent**, **Channel**, **SpeedDial**, **Presence**.
- The shipped mail slice stays read-only until [ADR-0040](../../adr/0040-rudimentary-mail-client-in-the-hub.md) is built. A **DirectoryPerson** save still does not write a source by itself. [ADR-0028](../../adr/0028-explicit-address-book-writes.md) is the write decision.
