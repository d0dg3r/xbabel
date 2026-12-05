# Feature Spec: Chats, Groups, and Channels

**Status:** ready-for-agent

## Problem Statement

The **Hub** has one Chats icon. It lists every **Conversation** — Direct, bot, Group, and **MeetingChat** — and, under a heading, every **Channel**. A 1:1, a group, and a meeting conversation are different work, and a **Channel** is not a **Conversation**. The user cannot open each of those three lists from its own icon.

## Solution

The rail replaces that one icon with three, in this order: **Chats**, Groups, Channels. **Chats** lists Direct and bot **Conversation**s. Groups lists Group and **MeetingChat**. Channels lists **Channel**s and nothing else. Each icon opens the same message stream and composer the **Hub** already uses, and each remembers its own open **Conversation** or **Channel**, its own filter, and — for the two **Conversation** icons — its own triage. [ADR-0029](../../adr/0029-chats-groups-and-channels-rail.md) records why. [ADR-0023](../../adr/0023-icon-rail.md) still decides an icon-only rail.

**Personen** already ships. The rail keeps that icon, with the hover names and people glyph it already has, immediately after Channels and before **Calls**. Shortcuts run 1–9: the three lists are 3, 4, and 5, **Personen** is 6, and **Calls**, Drafts, and **Settings** are 7, 8, and 9. This spec does not rebuild **Personen**.

## User Stories

### Rail

1. As a user, I want Chats, Groups, and Channels as three icons, so that each list has its own place.
2. As a user, I want them in that order after Calendar, with the existing **Personen** icon immediately after Channels and before **Calls**, so that the three lists stay one block and **Personen** stays on the rail.
3. As a user, I want the shortcuts to be 3, 4, and 5 for those three icons, 6 for **Personen**, and 7, 8, and 9 for **Calls**, Drafts, and **Settings**, so that each icon has its own key.
4. As a user, I want those shortcuts ignored while a text input is focused, so that typing a digit does not leave the composer.
5. As a user, I want the Chats hover name to be «Chats» in German and in English, so that the 1:1 list keeps the name it already has.
6. As a user, I want the Groups hover name to be «Gruppen» in German and «Groups» in English, so that the name follows the **InterfaceLanguage**.
7. As a user, I want the Channels hover name to be «Kanäle» in German and «Channels» in English, so that the name follows the **InterfaceLanguage**.
8. As a user, I want Chats to keep the speech-bubble glyph, Groups to use the people glyph, and Channels to use the hash glyph, in the same stroke as the other rail icons, so that the three lists are distinguishable with the name hidden.
9. As a user, I want the Channels icon to stay when the active **Context** has no **Channel**, including Personal, so that the list being empty does not remove the icon.
10. As a user, I want each of the three icons to badge the sum of the unread counts on its own rows in the active **Context**, so that the badge matches the list I will open.
11. As a user, I want no badge when that sum is zero, so that a read list stays clean.

### Lists

12. As a user, I want Chats to list only Direct and bot **Conversation**s, so that a 1:1 stays out of the group list.
13. As a user, I want Groups to list only Group and **MeetingChat** **Conversation**s, so that a group and a meeting conversation share that icon.
14. As a user, I want a **MeetingChat** row to keep the mark «Meeting», so that a meeting conversation is visible inside Groups.
15. As a user, I want a Direct row to keep the other **Participant**'s email when it is known, so that two people with the same name stay distinct.
16. As a user, I want Channels to list only **Channel**s, with title, **Account** badge, latest line, and unread count, so that a **Channel** is not a **Conversation** row.
17. As a user, I want **Channel** rows to leave the Chats and Groups panes, so that the heading under the **Conversation** list is gone.
18. As a user, I want each list to follow the active **Context**, so that Work, Personal, and All behave as they do on the rest of the **Hub**.
19. As a user, I want the **Account** badge to stay on each row, so that the owning **Account** stays visible.
20. As a user, I want Chats and Groups to keep triage All, Unread, and Mentions, each with its own tab and its own counts, so that filtering one list does not filter the other.
21. As a user, I want Channels to have its own filter text and no triage, so that a **Channel** list is not given mention tabs it does not have.
22. As a user, I want the filter placeholder to name the list I am in, so that Chats, Groups, and Channels do not share the placeholder «Chats filtern».
23. As a user, I want the pane heading to name the list I am in, so that the heading matches the icon.
24. As a user, I want a switch of icon to leave the other icon's filter and triage where I left them, so that coming back restores that list's own narrowing.

### Open Conversation and Channel

25. As a user, I want a row to open that **Conversation** or **Channel** in the same message stream and composer, so that the three icons do not invent a second reading surface.
26. As a user, I want a row not to switch me into a **Call** or a **MeetingStage**, so that reading stays on the icon I chose.
27. As a user, I want each icon to remember the **Conversation** or **Channel** I opened there, so that leaving and coming back shows it again.
28. As a user, I want a **Conversation** or **Channel** to stay hidden while another of the three icons is active, so that a Direct is not still open on Groups or Channels.
29. As a user, I want a **Context** change to hide a row that is outside the filter and to keep the memory, so that switching back to a **Context** that includes it shows it again.
30. As a user, I want the message stream empty while the remembered row is outside the active **Context**, so that a hidden row is not drawn as if it were in the list.
31. As a user, I want J and K to move the list of the active icon, including **Channel** rows, so that the keys follow whichever list is open.
32. As a user, I want J and K to do nothing while a text input is focused or the list is empty, so that the keys do not steal typing.
33. As a user, I want `Ctrl+.` , send, refresh, summarise, translate, and the person card to follow an open **Conversation** or **Channel** on all three icons, so that those actions are not stuck on the old Chats icon.
34. As a user, I want Anrufen and Video only on a Direct, so that a Group, a **MeetingChat**, and a **Channel** do not gain those actions.
35. As a user, I want «Ältere Chats werden geladen…» on Chats and on Groups while older Org pages are still arriving, so that both **Conversation** lists explain the wait.
36. As a user, I want Channels to omit that line, so that a **Channel** list does not claim chats are loading.

### Today, search, drafts, and Calls

37. As a user, I want **Today** to list unread **Conversation**s from Chats and Groups, and no **Channel**s, so that **Today** stays a **Conversation** list.
38. As a user, I want at most five of those rows, so that **Today** does not become the full list.
39. As a user, I want «Alle Chats» gone, so that there is no jump into a single list that no longer exists.
40. As a user, I want a **Today** row to open that **Conversation** and activate the icon that owns its kind, so that a Group opens Groups and a Direct opens Chats.
41. As a user, I want people search to stay on Chats and on **Calls**, and to stay off Groups and Channels, so that those two icons only filter their own rows.
42. As a user, I want a **DirectoryPerson** to open the Direct and activate Chats, so that starting a 1:1 lands on Chats.
43. As a user, I want that same **DirectoryPerson** to stay on **Calls** and open the in-call chat panel when that **Conversation** is the active **Call**, so that an ongoing **Call** is not replaced by Chats.
44. As a user, I want accepting a chat **DraftProposal** to open the **Conversation** on the icon that owns its kind, so that a draft for a Group opens Groups.
45. As a user, I want the in-call chat panel to stay on the **Call**, so that opening a **MeetingChat** from Groups does not move the live **Call**.
46. As a user, I want the compact bar of a dialing or connected **Call** on Groups and on Channels, as it already appears on Chats, so that I can return to the **Call** from either list.
47. As a user, I want the tray unread number to keep counting **Conversation**s and **Channel**s with a non-zero unread count across every **Context**, so that this split does not change the tray.

### Launch

48. As a user, I want the **Hub** to open on whichever of the nine icons was active last, including Groups, Channels, and **Personen**, so that a restart returns me there.
49. As a user, I want Settings to offer Groups and Channels with the same names as the rail, so that I can choose them as the start icon.
50. As a user, I want a stored start value the **Hub** does not know to open Today, so that an old or foreign value stays safe.

## Implementation Decisions

- The **Hub** gains two sections, Groups and Channels. Chats remains the Direct and bot section. Kinds already stored stay the membership rule: Direct and bot on Chats, Group and **MeetingChat** on Groups, **Channel** on Channels. A **Channel** is not stored as a **Conversation**.
- The rail entry carries the hover name for the active **InterfaceLanguage**, the shortcut digit, the badge sum, and a glyph identity: speech bubble, people, or hash. The shell paints those with the Lucide set it already uses, adding the people and hash assets in that same stroke.
- One shared message stream and composer serves whichever **Conversation** or **Channel** is open. Each of the three sections keeps its own selection, filter text, and, for Chats and Groups, triage tab. Switching **Context** filters the visible rows and shows the remembered selection only while that row remains visible.
- **Today** drops the jump that opened the single Chats section once more than five unread **Conversation**s existed. A row opens the owning section. The tray formula is unchanged.
- People search stays the control Chats and **Calls** already have. Groups and Channels do not gain it. A **DirectoryPerson** and a chat **DraftProposal** select the section that owns the **Conversation**, except when that **Conversation** is the active **Call**: the **Hub** stays on **Calls** and opens the existing in-call chat panel.
- J/K, the inspector shortcut, send, refresh, summarise, translate, and the person card follow an open **Conversation** or **Channel** on any of the three sections. Direct call actions stay limited to a Direct. The older-pages line is shown for the **Conversation** archive on Chats and Groups only. The compact active-**Call** bar includes Groups and Channels.
- The stored launch section accepts Groups and Channels. Deserialization of an unknown value still resolves to Today. The Settings control lists the nine rail sections, including **Personen**.
- **Personen** already ships. This spec keeps that icon immediately after Channels, with the hover names «Personen» / «People» and the people glyph it already has. Groups uses the people glyph as well. This spec does not rebuild **Personen** or **Neuer Chat**.
- No Provider protocol, sync, or token storage changes. Secrets stay off plain disk.

## Testing Decisions

- Tests drive the **Hub** controller, the seam already used for the rail, the **Conversation** list, **Channel**s, **Today**, launch section, directory open, and draft accept. One behavior per test. Expected rows, names, digits, badges, and the active section are literals from the arranged **Conversation**s and **Channel**s.
- The test asserts the glyph identity the rail entry exposes. It does not render a window or compare SVG pixels.
- A criterion that names the **Hub** is red until a **Hub** controller test fails for that behavior. Provider-only coverage does not close it.
- Prior art is the rail shortcut tests, the **Conversation** and **Channel** list tests, the **Today** unread tests, the launch-section tests, and the directory and draft tests on the **Hub** controller.

## Out of Scope

- Building the **Personen** section, its shortcut, or **Neuer Chat**.
- Removing the people search that Chats and **Calls** already have.
- A fourth icon for **MeetingChat** alone.
- Hiding the Channels icon when its list is empty.
- Changing the tray unread formula, **QuietHours**, or the tray menu.
- Changing the in-call chat panel, media, or **Call** devices.
- A **MeetingStage** layout change.
- Command-palette search over **Conversation**s or **Channel**s.
- New message types, **Channel** storage inside the **Conversation** archive, or any token written to plain disk.

## Further Notes

Glossary: **Conversation** is a Direct, a Group, a bot **Conversation**, or a **MeetingChat**. Direct and bot share one list. Group and **MeetingChat** share another. A **Channel** has its own list. A **MeetingChat** is not the **Call** or the **MeetingStage**.
