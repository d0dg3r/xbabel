# Feature Spec: Settings Account Lifecycle

**Status:** done

## Problem Statement

**Settings** can connect an **Account**, but the detail card cannot change the name the **Hub** shows or the **Account**'s **Context**. Replacing a keyring secret or an OAuth grant means connecting a second **Account**. «Konto löschen» removes the **Account** immediately, with no question and no statement of what disappears. That removal only succeeds when the id sits in the **Account** configuration list, so a row that exists only as a **CalendarSource**, **MailSource**, or **AddressBookSource** stays put. Mail, address-book, chat, and plugin backing for an id that does have an **Account** row can also survive the removal.

## Solution

On the existing **Account** detail card, the **Hub** name and the **Context** become editable, a keyring or OAuth **Account** can replace its secret without a new id, and removal asks once before anything is deleted. Teams keeps «Anmeldefenster öffnen» as the way to replace a **Session**. The card gains no extra save button and no system dialog. Later settings gaps (sources, appearance, call devices, notifications, startup, sync interval, time zone) stay a separate program.

## User Stories

1. As a user, I want to change the name the **Hub** shows for an **Account** that has its own configuration row, so that the list and the detail card use my label.
2. As a user, I want that rename to leave the **Provider** identity line (email, handle, host, or extension) unchanged, so that the label and the identity stay distinct.
3. As a user, I want a rename on a configuration row to leave **CalendarSource**, **MailSource**, and **AddressBookSource** names unchanged, so that a calendar keeps the name I already see in the calendar.
4. As a user, I want the title of a row that exists only as sources to edit the name the list already shows, so that a source-only **Account** still has a label I can fix.
5. As a user, I want other sources of that same **Account** to keep their own names when I edit that title, so that one label change does not rename every feed.
6. As a user, I want the new name to apply when I press Enter or leave the field, so that I do not hunt for a save button.
7. As a user, I want an empty or whitespace-only name to be refused and the previous name to remain, so that the **Account** never loses its label.
8. As a user, I want to switch an **Account** between **Work** and **Personal** from the detail card, so that I can correct the **Context** I chose while connecting.
9. As a user, I want that switch to apply immediately, so that the card does not grow a save button.
10. As a user, I want the switch to move the **Account** and every **CalendarSource**, **MailSource**, and **AddressBookSource** that belongs to it, so that the **Account** does not sit in two **Context**s at once.
11. As a user, I want the same switch to move chat, SIP, Matrix, Slack, Talk, and plugin rows of that **Account**, so that the list heading and the backing row agree.
12. As a user, I want existing **Conversation**s, **Channel**s, and **DraftProposal**s of that **Account** to show under the new **Context** without a new sync, so that history follows the **Account**.
13. As a user, I want a running Teams **Session** to keep its profile and stay up across a **Context** switch, so that changing **Work** to **Personal** is not a sign-out.
14. As a user, I want a **CalendarSource** that was the default for the old **Context** to stop being that default after the move, so that the old **Context** does not point at a source that left.
15. As a user, I want the new **Context** to keep whatever default it already had, so that a move does not replace a default I set on purpose.
16. As a user, I want «Erneut anmelden» on an **Account** whose secret lives in the OS keyring or in an OAuth grant, so that I can replace a password or grant without a second **Account**.
17. As a user, I want that form to show the current identity as fixed text and to replace only the secret, so that re-authentication does not edit the email, host, or handle.
18. As a user, I want the replacement to keep the same **Account** id, so that sources and history stay attached.
19. As a user, I want Teams to keep «Anmeldefenster öffnen» and not gain a second sign-in button, so that a **Session** is replaced the way it already is.
20. As a user, I want an **Account** with no replaceable secret (a plugin, a read-only ICS feed) to omit «Erneut anmelden», so that the card does not offer an action that has nothing to replace.
21. As a user, I want «Konto löschen» to ask once before anything is removed, so that a mis-click does not drop the **Account**.
22. As a user, I want that question to name the **Hub** label and to say that sources, keyring secrets, and the local history of this **Account** will go away, so that I know what «gone» means.
23. As a user, I want the question to replace the delete action with «Trennen» and «Abbrechen» on the card, so that I answer in the **Hub** and not in a system dialog.
24. As a user, I want «Abbrechen» to leave the **Account**, its secrets, its sources, and its history as they were, so that backing out is safe.
25. As a user, I want «Trennen» to remove the **Account** even when it exists only as a **CalendarSource**, **MailSource**, or **AddressBookSource**, so that every row in the list can leave.
26. As a user, I want «Trennen» to drop every backing row for that id (calendar, mail, address book, SIP, Matrix, Slack, Talk, plugin), the keyring secrets, and the local **Conversation** / **Channel** / **DraftProposal** history, so that the **Account** does not leave pieces behind.
27. As a user, I want a Teams **Session** to stop as part of «Trennen», so that a removed **Account** does not keep a signed-in profile running.
28. As a user, I want the new labels in both **InterfaceLanguage**s, with Swiss spelling in German, so that the card matches the rest of **Settings**.

## Implementation Decisions

- **One seam, the Hub controller.** It exposes the **Account** title change, the **Context** change, whether «Erneut anmelden» is available, the re-authentication commit that replaces a secret for an existing id, and the removal question (armed, cancelled, or committed). The GPUI shell renders that model on the existing detail card and does not decide empty-name refusal, which rows move, or what removal deletes.
- **Title.** A configuration row stores the **Hub** label on that row. A source-only row stores the edited title on the record whose name the list already shows. Sibling sources of the same id keep their names. Enter or leaving the field commits. Empty and whitespace-only input is refused and the stored label stays.
- **Context.** The switch updates **Context** on every configured row that carries that **Account** id, and on stored **Conversation**s, **Channel**s, and **DraftProposal**s for that id, then persists. A running Teams **Session** is not stopped and its profile directory stays, because a Teams partition is already derived from the **Account** id. If a moved **CalendarSource** id is the default for the **Context** it left, that default becomes unset. The destination **Context** keeps its current default.
- **Re-authentication.** The action is present for an **Account** with a replaceable keyring secret or OAuth grant. It reuses that **Provider**'s connect fields, with identity fields fixed, and writes the new secret to the OS keyring under the same id. Teams does not gain this action. A plugin or ICS **Account** with nothing to replace does not gain it. No token is written to plain config, logs, or SQLite (ADR-0004, ADR-0018).
- **Removal.** Arming removal does not delete. The armed state names the **Hub** label and the three losses (sources, keyring secrets, local history). Cancel clears the armed state and writes nothing. Commit stops a Teams **Session** for that id when one is running, deletes every backing row and keyring secret for that id, forgets local history, clears a default calendar that pointed at a removed source, and persists. Commit works for a source-only id.
- **Copy.** German uses «Trennen» and «Abbrechen» and Swiss spelling. English uses "Disconnect" and "Cancel". The existing delete label still arms the question. No second filled gold button is added to the detail card (ADR-0017).
- **No new ADR.** The behavior follows the existing **Account** / **Context** / **Session** terms. Dark mode stays (ADR-0017).

## Testing Decisions

A good test asserts what the Hub controller returns and how configuration, keyring secrets, stored history, defaults, and the armed-removal state change. It does not render GPUI, does not launch Chromium, and does not treat a secret helper as a second public seam.

The only seam is the Hub controller, exercised with fakes and an in-memory secret store, the same way **Account** removal and **Settings** are already tested.

Cover at least: renaming a configuration row leaves identity and source names unchanged; renaming a source-only row changes the listed name and leaves sibling source names; empty and whitespace names leave the previous label; a **Context** switch moves every backing row and stored **Conversation**s, **Channel**s, and **DraftProposal**s; a Teams **Session** spec is still wanted after the switch; a departed default calendar is cleared and the destination default stays; «Erneut anmelden» is offered only for a replaceable secret or OAuth grant and keeps the id while replacing the secret; Teams, plugin, and secret-less ICS omit it; arming removal deletes nothing; cancel deletes nothing; commit removes a configuration **Account** and a source-only **Account**, including mail, address book, chat, SIP, and plugin rows, their secrets, and local history.

Shell copy and the card follow the controller model. They are not a second automated seam.

## Out of Scope

- Removing or recoloring a single **CalendarSource**, **MailSource**, or **AddressBookSource** without removing the **Account**, and choosing the default calendar from the card (program step 2).
- A light theme, type size, or density. ADR-0017 keeps dark mode.
- Microphone, camera, and speaker choice, specified in [`settings-hub-call-devices`](../settings-hub-call-devices/spec.md).
- Notification sounds, desktop popups, or per-**Account** badge-only alerts beyond **Context** quiet hours.
- Autostart and which section opens on launch. A Teams **Session** without a window stays ADR-0015.
- Sync interval and time zone.
- Editing the **Provider** identity (email, handle, host, extension) or the plugin command path.
- A system dialog, a save button, or a second **Account** created by re-authentication.
- Changing OAuth wire protocols or **HubBackup** sealing.

## Further Notes

- Glossary: **Account** (the **Hub** label is separate from the **Provider** identity), **Context**, **Session**, **Settings**, **CalendarSource**, **MailSource**, **AddressBookSource**, **Conversation**, **Channel**, **DraftProposal**, **InterfaceLanguage**.
- ADR-0004 and ADR-0018: secrets stay in the OS keyring; Teams tokens stay off plain disk. ADR-0017: one surface system, dark mode, at most one filled gold button on the front surface.
- Program after this spec, each its own spec when its turn comes: (2) sources on the **Account** ([`settings-account-sources`](../settings-account-sources/spec.md)), (3) **HubTextSize** ([`settings-hub-text-size`](../settings-hub-text-size/spec.md)), (4) **HubCallDevices** ([`settings-hub-call-devices`](../settings-hub-call-devices/spec.md)), (5) notifications, (6) startup, (7) sync interval and time zone. The reference surfaces are [`hub-reference-surfaces`](../hub-reference-surfaces/spec.md).
- README roadmap row 6 points here. `docs/HANDOFF.md` is not the work list.
