# Five Hub Modules Own Their State

The Hub controller holds the live **Call**, **AddressBookSource** writes, people search, inbox paging, and the **Conversation** / **Channel** stream on one struct. A caller has to know all of them to change one. Five modules own that state, in `xbabel-app`. The Hub calls them.

## Considered Options

- **Split the files and leave the state on HubController:** rejected. The interface stays as wide as the implementation, and a test still boots the whole Hub to see one outcome.
- **A new crate per module:** rejected. Each crate would have one caller, a hypothetical seam.
- **One place check for every Call:** rejected. A **Conversation**, a **Person** path, and the dial field already disagree. Collapsing them would change who may place a **Call**.
- **Fold call history into the Call module:** rejected. The book and its filter outlive the live **Call**. The end sequence records one finished row.
- **Fold HubCallDevices into the Call module:** rejected. [ADR-0029](0029-computer-lists-call-devices.md) already says a choice during the **Call** does not replace the saved devices, and a **MeetingStage** does not use them. The card stays outside. The **Call** applies the saved devices once.
- **Fold MeetingStage into the Call:** rejected. [ADR-0003](0003-hybrid-calling-and-meeting-stage.md).
- **One search text for Personen, Neuer Chat, and Calls:** rejected. Personen and Neuer Chat keep their own texts. Chats, Calls, and the cockpit share one text, because they already share one field.
- **Page numbers on the Hub:** rejected. Teams walks Org pages, media polls, and directory polls inside the adapter. The Hub asks for the conversation list, the open stream, and load-more.
- **Drop an archive line:** rejected. [ADR-0022](0022-bounded-conversation-list-archive.md) and [ADR-0029](0029-chats-groups-and-channels-rail.md) stay. Org still shows «Ältere Chats werden geladen…» while `backwardLink` runs. «Weitere laden…» stays for a provider that has older pages and does not walk them, capped at five pages.
- **A module for the tray, hotkeys, or the Presence picker in this split:** rejected. They stay Hub callers and read the **Call** and the stream.

## Consequences

The order is the dependency order. **Call** first, then the address-book module, then search, then the **ChatProvider** walk, then the stream. Each later module calls the earlier one.

The **Call** module has one end sequence. Hangup and `CallEvent::State(Ended)` clear the same fields, including `incoming_on_stage`. **Session** use, the window after the **Call**, and the **Presence** saved around the banner move with that sequence. A **MeetingStage** only reads the flag. The three place checks stay three. The history module owns the book and the filter.

The address-book module owns explicit **AddressBookSource** writes, the local **DirectoryPerson** save, and kept **Account**s. `PersonMailIndex` stays the merge implementation in `xbabel-core`. **Call**, stream, and search report that an **Account** was used for a **Person**. They do not hold the map. Search, save, opening a **Conversation**, and placing a **Call** still do not write a source ([ADR-0028](0028-explicit-address-book-writes.md)). The UI stops copying a **Person**'s name, emails, and phones back in. The module reads the **Person**.

Search owns the three texts and the row actions they already have. The shared field shows chat, audio, video, and SIP paths, and no «Hinzufügen». A row click runs only when one path exists. Personen keeps «Hinzufügen» and the directory error. Neuer Chat stays chat-only. The module calls one search and gets hits. Directory `begin`/`take` stays inside the Teams adapters.

**ChatProvider** stays the one seam in `xbabel-core` ([ADR-0005](0005-provider-contracts-and-ipc-plugins.md)). The Org walk lives in `xbabel-teams`. Slack, Matrix, Talk, and IPC stay one-shot. Reactions, GIF, scheduled messages, typing, and read receipts stay on the interface.

The stream owns the three remembered opens and the three filters. The Hub passes the active rail icon and **Context**. Paint receives one prepared stream: list, title, messages, **CodeBlock**s already placed, and one send. **Today** asks the stream for unread rows and for the icon that owns a row. The one-second tick stays on the Hub and calls refresh on the stream and on search. It does not see a page number.

A test of an outcome lives on the module that owns it. The old Hub test of that same outcome goes away once the module test exists. The Hub keeps tests that a caller used the module: **Today** opens the owning icon, the rail sums unread, a **MeetingStage** reads the flag, **Settings** stores **HubCallDevices**, and the composer sends.

No new glossary term. Chats, Groups, and Channels stay three rail icons ([ADR-0029](0029-chats-groups-and-channels-rail.md)).
