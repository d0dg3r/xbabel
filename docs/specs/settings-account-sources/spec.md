# Feature Spec: Settings Account Sources

**Status:** done

## Problem Statement

**Settings** can show the **CalendarSource**s, **MailSource**s, and **AddressBookSource**s of an **Account**, and it can turn a source on or off and recolor a **CalendarSource**. It cannot remove one source without the **Account**. On the mixed calendar list, «Konto löschen» still removes the whole **Account**. Two **CalendarSource**s with the same name are only a name, so the **Account** they belong to is invisible wherever those sources stand side by side. The default **CalendarSource** of a **Context** is a badge on the card. The card cannot set it. The existing default choice lists sources by name alone.

## Solution

A source row can remove that source after one question on the row. The **Account** stays, unless the **Account** existed only as sources and this was the last one. The default **CalendarSource** of a **Context** can be set from the card and from the existing choice, and both show the same default. Wherever **CalendarSource**s of more than one **Account** are listed together, the **Hub** name of the **Account** sits under the calendar name. Color, the on/off switch, and connecting a source stay as they are.

## User Stories

1. As a user, I want to remove one **CalendarSource** without removing its **Account**, so that a calendar I no longer want can leave on its own.
2. As a user, I want to remove one **MailSource** without removing its **Account**, so that one mailbox can leave while the **Account** stays.
3. As a user, I want to remove one **AddressBookSource** without removing its **Account**, so that one address book can leave while the **Account** stays.
4. As a user, I want a switched-off source to be removable the same way, so that hiding a source is not the only way to drop it.
5. As a user, I want a read-only **CalendarSource** to be removable the same way, so that a holidays calendar can leave.
6. As a user, I want sibling sources of the same **Account** to stay, so that removing one calendar does not drop mail or another calendar.
7. As a user, I want the **Account** to stay connected, so that removal does not sign me out or delete the remote calendar, mailbox, or address book.
8. As a user, I want a **UnifiedEvent** that came only from the removed **CalendarSource** to disappear locally, so that the **Hub** does not keep a calendar I removed.
9. As a user, I want a **UnifiedEvent** that also belongs to another **CalendarSource** to stay, without the removed source, so that a merged event is not lost.
10. As a user, I want **MailMessage**s of a removed **MailSource** to disappear locally, so that the person sheet does not keep that mailbox.
11. As a user, I want a **Person** who remains through another **AddressBookSource** or remaining mail to stay, so that one removed source does not erase someone I still know.
12. As a user, I want a **Person** who existed only through the removed source to leave with it, so that the **Hub** does not keep an empty identity.
13. As a user, I want a secret that belongs only to the removed source (an IMAP password, a CardDAV password) to go with it, so that a dropped mailbox does not leave its password in the keyring.
14. As a user, I want a secret that belongs to the **Account** (a Google grant, a CalDAV password, a Teams Graph token) to stay while the **Account** row stays, so that another source of that **Account** keeps working.
15. As a user, I want an **Account** that has its own configuration row to remain when its last source is gone, so that Teams, chat, or SIP is not dropped because the calendar left.
16. As a user, I want a running Teams **Session** to stay up when a source of that **Account** is removed, so that dropping a calendar is not a sign-out.
17. As a user, I want an **Account** that exists only as sources to leave the list when its last source is removed, so that an empty source-only row does not linger.
18. As a user, I want that last removal to take the **Account**'s secrets with the list row, so that a vanished **Account** does not leave a grant behind.
19. As a user, I want removal to ask on the source row before anything is deleted, so that a mis-click does not drop the source.
20. As a user, I want that question to name the source and to say that the local stock of this source will go, so that I know what «gone» means.
21. As a user, I want the question, when this removal will drop a source-only **Account**, to say that the **Account** leaves the list and its secrets go, so that the larger loss is visible.
22. As a user, I want the question, when the source is the default of its **Context**, to say that the default will go, so that I am not surprised when new events lose their target.
23. As a user, I want that question not to name some other source as the next default, so that removal does not appoint a successor.
24. As a user, I want «Trennen» and «Abbrechen» to replace only the remove action, so that I answer on the row and not in a system dialog.
25. As a user, I want «Abbrechen» to leave the source, its secret, its local stock, and the default as they were, so that backing out is safe.
26. As a user, I want the on/off switch and the color dot to stay usable while the question is armed, so that the question does not freeze the rest of the row.
27. As a user, I want using that switch, that color dot, or setting the default to leave the question armed, so that a side action is not a hidden cancel.
28. As a user, I want only one removal question armed at a time, so that two rows do not both wait for «Trennen».
29. As a user, I want arming a source question to disarm an armed **Account** question and any other source question, so that the armed question is the one I just opened.
30. As a user, I want arming an **Account** question to disarm a source question, so that disconnecting the **Account** replaces a half-finished source removal.
31. As a user, I want the calendar question on the **Account** card and on the mixed calendar list, so that both places remove a **CalendarSource** and not the **Account**.
32. As a user, I want the mail and address-book question only on the **Account** card, so that those sources are removed where they are listed.
33. As a user, I want «Konto trennen» to stay on the **Account** card, so that dropping the **Account** and dropping one source stay different actions.
34. As a user, I want the default of a **Context** to be one switched-on, writable **CalendarSource** of that **Context**, so that new events have a single write target.
35. As a user, I want to set that default from the **Account** card, immediately, so that the card does not grow a save button or a second question.
36. As a user, I want the same default from the existing **Context** choice, so that the choice and the card cannot disagree.
37. As a user, I want that choice to keep existing, so that I can still pick a default without opening an **Account**.
38. As a user, I want the **Work** choice to offer only switched-on, writable **CalendarSource**s of **Work**, and the **Personal** choice only those of **Personal**, so that a calendar cannot become the default of the other **Context**.
39. As a user, I want the row that is already the default to show the badge and no second set-default action, so that the current default is marked rather than offered again.
40. As a user, I want switching off the current default to clear the default of that **Context**, so that the badge does not sit on a source new events will not use.
41. As a user, I want a read-only or switched-off **CalendarSource** to be unable to become the default, so that the default stays a real write target.
42. As a user, I want removing the current default to clear it and to promote nothing, so that an explicit choice is the only way to name the next one.
43. As a user, I want the **Hub** name of the **Account** under the calendar name wherever **CalendarSource**s of more than one **Account** are listed together, so that two calendars named the same are distinguishable.
44. As a user, I want that **Account** name on the mixed calendar list and on the default choice, so that those lists are not name-only.
45. As a user, I want the open **Account** card to omit a repeated **Account** name on its own sources, so that the card title remains the **Account**.
46. As a user, I want two same-named **CalendarSource**s of one **Account** to stay distinguishable by their color dots, so that the **Hub** does not invent a second name.
47. As a user, I want the new labels in both **InterfaceLanguage**s, with Swiss spelling in German, so that the rows match the rest of **Settings**.

## Implementation Decisions

- **One seam, the Hub controller.** It exposes source removal (armed, cancelled, or committed) for a **CalendarSource**, **MailSource**, or **AddressBookSource**, whether a source may be removed, the copy of the armed question, the default **CalendarSource** of each **Context**, and the **Hub** label shown under a **CalendarSource** when sources of more than one **Account** are listed together. The GPUI shell renders that model on the existing **Account** card, the mixed calendar list, and the existing default choice. The shell does not decide what removal deletes, which secret survives, or which source may be the default.
- **Removal.** Arming deletes nothing. «Trennen» and «Abbrechen» replace only the remove action. The switch, the color dot, and setting the default stay available and do not disarm the question. Cancel writes nothing. Commit deletes that source row and the local stock that belongs only to it: a **UnifiedEvent** loses that source and is deleted only when no source remains; **MailMessage**s of that **MailSource** go; the **AddressBookSource** contribution is dropped and a **Person** remains when another source or remaining mail still identifies them. A source-scoped secret goes with the source. An **Account**-scoped secret stays while an **Account** row remains. A configuration **Account** with no sources left stays, and a running Teams **Session** is not stopped. A source-only **Account** whose last source is committed leaves the list, and that commit takes the **Account**'s secrets. Commit of the current default clears that **Context**'s default and does not select another. One question is armed at a time: arming a source disarms an **Account** question and any other source question; arming an **Account** question disarms a source question.
- **Where the question appears.** **CalendarSource** rows on the **Account** card and on the mixed calendar list arm this source question. The mixed list no longer commits **Account** removal from a calendar row. **MailSource** and **AddressBookSource** questions exist only on the **Account** card. Disconnecting the **Account** stays the **Account** card question from the lifecycle spec.
- **Question copy.** The armed question names the source and the loss of its local stock. When commit would drop a source-only **Account**, it also says that the **Account** leaves the list and its secrets go. When the source is the default of its **Context**, it also says that the default goes, and it names no successor.
- **Default.** Only a switched-on, writable **CalendarSource** of a **Context** can be that **Context**'s default. Setting it from the card or from the existing choice writes the same value immediately. The choice lists, per **Context**, only the sources that may be that default, each with the **Hub** label of its **Account** under the calendar name. The row that is already the default shows the badge and no set-default action. Switching a current default off clears it. A source of the other **Context** cannot be selected.
- **Identity.** On any list that shows **CalendarSource**s of more than one **Account**, including the mixed calendar list and the default choice, the **Hub** label of the **Account** is part of the row. The open **Account** card does not repeat it. Same-named sources of one **Account** keep their color dots and gain no invented name.
- **Copy.** German uses «Trennen» and «Abbrechen» and Swiss spelling. English uses "Disconnect" and "Cancel". The existing remove label still arms the question. No second filled gold button is added (ADR-0017). No token is written to plain config, logs, or SQLite (ADR-0004, ADR-0018).
- **No new ADR.** The behavior follows **Account**, **Context**, **CalendarSource**, **MailSource**, and **AddressBookSource**. Dark mode stays (ADR-0017).

## Testing Decisions

A good test asserts what the Hub controller returns and how configuration, keyring secrets, stored **UnifiedEvent**s, mail and **Person** stock, the default of each **Context**, and the armed question change. It does not render GPUI, does not launch Chromium, and does not treat a secret helper or a remote provider as a second public seam.

The only seam is the Hub controller, exercised with fakes and an in-memory secret store, the same way **Account** removal and **Settings** are already tested.

Cover at least: committing a **CalendarSource**, **MailSource**, or **AddressBookSource** removal leaves the **Account** and sibling sources; a **UnifiedEvent** that only used the removed source is gone and a merged one remains without that source; **MailMessage**s of the removed **MailSource** are gone; a **Person** who still has another source stays and one who does not leaves; an IMAP or CardDAV secret for that source is gone while a Google, CalDAV, or Graph **Account** secret remains; a configuration **Account** remains with no sources and its Teams **Session** spec is still wanted; the last source of a source-only **Account** removes the list row and the **Account** secrets; arming deletes nothing; cancel deletes nothing; the armed copy names the source and the local stock, adds the **Account** loss only for a last source-only row, and adds the default loss only when that source is the default, without naming a successor; the switch, the color, and setting the default do not disarm; only one question is armed, and arming either kind disarms the other; a disabled or read-only source can be armed; the default can be set from the card and from the **Context** choice to the same id; a switched-off or read-only source and a source of the other **Context** cannot become it; switching off or removing the current default clears it and promotes nothing; the row model for a mixed list includes the **Hub** label under the calendar name; the open **Account** card's own sources do not repeat that label.

Shell copy and the rows follow the controller model. They are not a second automated seam.

## Out of Scope

- Renaming a **CalendarSource**, **MailSource**, or **AddressBookSource**.
- Connecting a new source, or changing OAuth, CalDAV, IMAP, or CardDAV connect flows.
- The event inspector's source line.
- Disconnecting an **Account**, already specified in `settings-account-lifecycle`.
- A light theme or a user-chosen density. Text size is [`settings-hub-text-size`](../settings-hub-text-size/spec.md). ADR-0017 keeps dark mode.
- Microphone, camera, and speaker choice, specified in [`settings-hub-call-devices`](../settings-hub-call-devices/spec.md).
- Notification sounds, desktop popups, or per-**Account** badge-only alerts beyond **Context** quiet hours.
- Autostart and which section opens on launch.
- Sync interval and time zone.
- A system dialog, a save button, or a second **Account** created by removing a source.

## Further Notes

- Glossary: **Account** (the **Hub** label identifies a **CalendarSource** listed with other **Account**s), **Context** (at most one switched-on, writable **CalendarSource** is its default), **CalendarSource**, **MailSource**, **AddressBookSource**, **UnifiedEvent**, **MailMessage**, **Person**, **Session**, **Settings**, **InterfaceLanguage**.
- ADR-0004 and ADR-0018: secrets stay in the OS keyring; Teams tokens stay off plain disk. ADR-0017: one surface system, dark mode, at most one filled gold button on the front surface.
- This is program step 2 after `settings-account-lifecycle`. Later, each its own spec: (3) **HubTextSize** ([`settings-hub-text-size`](../settings-hub-text-size/spec.md)), (4) **HubCallDevices** ([`settings-hub-call-devices`](../settings-hub-call-devices/spec.md)), (5) notifications, (6) startup, (7) sync interval and time zone. The reference surfaces are [`hub-reference-surfaces`](../hub-reference-surfaces/spec.md).
- `docs/HANDOFF.md` is not the work list.
