# Feature Spec: Hub Surface System

**Status:** done

## Problem Statement

The native **Hub** looks unfinished next to Teams. The rail is a stack of loud pills, brand colors are painted again in every section, and type has no clear steps. The **Hub** should feel as finished as current Teams while staying itself.

## Solution

The **Hub** keeps its labeled rail, **Context** filter, and sections, and draws that shell from one surface system (ADR-0017). Teams is the finish bar, not the layout. Gold on the existing navy surfaces is the only brand accent. Inter is the type, in three steps. Selection is a quiet gold tint. A visible surface has at most one filled gold button, and that button is the action that commits or enters. The **MeetingStage** stays the provider's own page.

## User Stories

1. As a user, I want the **Hub** to look like one product, so that moving between sections does not feel like a different app.
2. As a user, I want that finish to be on the level of current Teams, so that the **Hub** no longer looks like a rough prototype.
3. As a user, I want the **Hub** to keep its own layout, so that it does not become a copy of Teams.
4. As a user, I want the rail to stay labeled, so that sections are readable without guessing icons.
5. As a user, I want the **Context** filter to stay on the rail, so that Arbeit, Persönlich, and Alles stay where they are.
6. As a user, I want the same sections as today — **Today**, Calendar, Chats, Calls, Drafts, and **Settings** — so that the surface pass does not move features.
7. As a user, I want the **Hub** to stay dark, so that a light theme does not appear.
8. As a user, I want gold to be the only brand color, so that the **Hub** has one accent.
9. As a user, I want the navy surfaces to stay, so that the pass does not invent a new color world.
10. As a user, I want teal gone from the rail, filters, tabs, and buttons, so that it no longer competes with gold.
11. As a user, I want a **CalendarSource** color to stay the color of that source, so that event identity is not flattened into the brand accent.
12. As a user, I want warning and error to keep their own status colors, so that a problem is not shown as gold.
13. As a user, I want those status colors on the state itself, so that they are not a second filled button.
14. As a user, I want Inter for the shell, so that titles, text, and meta share one face.
15. As a user, I want Inter to ship with the **Hub**, so that the face is the same on a machine where Inter is not installed.
16. As a user, I want a title in Inter Semibold, so that the page has a clear head.
17. As a user, I want body text in Inter Regular, so that reading text is quieter than the title.
18. As a user, I want meta in Inter Regular, smaller and muted, so that hints sit below the body.
19. As a user, I want the rail denser than today's pills, so that the sections sit in a calm list.
20. As a user, I want that density to stay readable, so that labels do not collide.
21. As a user, I want the active rail item to be a quiet gold tint on the navy surface, so that selection is visible without a solid gold pill.
22. As a user, I want an inactive rail item to be text only, so that it does not sit on its own card.
23. As a user, I want the active **Context** filter to use that same quiet tint, so that the filter matches the rail.
24. As a user, I want an inactive **Context** filter to be text only, so that the filter is not a row of cards.
25. As a user, I want view switches such as day, week, and month to use that same tint, so that tabs match the rail.
26. As a user, I want each section to show one page header in the title step, so that I can see where I am.
27. As a user, I want cards to be one surface step on the navy family, so that a card is not a second brand color.
28. As a user, I want at most one filled gold button visible on the front surface, so that one action carries the weight.
29. As a user, I want that filled button to be the action that commits or enters, such as save or join, so that gold means "do this".
30. As a user, I want every other action to be text, so that secondary actions do not shout.
31. As a user, I want a surface with no commit-or-enter action to show no filled gold button, so that gold is not used as decoration.
32. As a user, I want an open editor, sheet, or command palette to be the front surface, so that the page behind it does not keep a second filled gold button.
33. As a user, I want **Today**, Calendar, Chats, Calls, Drafts, **Settings**, the command palette, the stage bar, and the reminder banner to use these same roles, so that chrome is shared.
34. As a user, I want type in those places to use the three Inter steps, so that body copy does not keep a second face.
35. As a user, I want the calendar grid's geometry left as it is, so that this pass does not redraw the grid.
36. As a user, I want the chat thread's layout left as it is, so that this pass does not redraw the transcript.
37. As a user, I want the **Settings** form structure left as it is, so that areas, search, and fields stay put.
38. As a user, I want cards and buttons inside those sections to already use the shared roles, so that the shell is consistent before the interiors are redesigned.
39. As a user, I want the **MeetingStage** to stay the provider's page, so that Teams, Meet, and Jitsi are not skinned.
40. As a user, I want section changes, the **Context** filter, and the command palette to behave as they do now, so that only the surface changes.
41. As a user, I want visible wording in both **InterfaceLanguage**s to stay as it is, so that this pass does not rewrite copy.
42. As a user, I want no new section and no removed section, so that the rail's jobs stay the same.

## Implementation Decisions

- **ADR-0017** is the decision. The **Hub** keeps its structure. Teams is the finish bar. The shell is one surface system. Interiors of the calendar grid, the chat thread, and the **Settings** forms are a later pass.
- **One module, the Hub surface system.** It is the only source of chrome roles: navy surfaces, the card surface, the three Inter steps (title Semibold, body Regular, meta Regular smaller and muted), quiet gold tint for a selected rail item, filter, or tab, text-only for the inactive ones, one filled gold role for the front surface's commit-or-enter action, and separate warning and error status roles. Teal is not a chrome role. A **CalendarSource** color is not a chrome role.
- **The GPUI shell consumes those roles** for the rail, the page header, cards, buttons, and type, including the command palette, the stage bar, and the reminder banner. It does not choose brand colors itself. It does not decide which sections exist.
- **The Hub controller stays the behavior seam** for sections, the **Context** filter, copy, and actions. This spec does not change that model. The shell asks the surface system how to paint, and the controller what to show.
- **A front surface** is the section, or the editor, sheet, or command palette open on top of it. Only the front surface may show the filled gold role, and only when it has an action that commits or enters. Status colors mark a warning or an error. They are not a second filled button.
- **Inter ships with the app** under the SIL Open Font License, loaded by GPUI. The **Hub** does not require Inter on the machine. Dark mode stays the gpui-kit dark theme. The kit palette is not the **Hub** surface system.
- **No schema change.** No new secrets. No new visible copy.

## Testing Decisions

A good test asserts the surface system's roles. It does not render GPUI, does not read pixels, and does not treat the shell or the Hub controller as a second seam. Prior art is the controller tests for **Today** and **Settings**: they assert what the module returns, and the shell is not automated.

The only seam is the Hub surface system.

Cover at least: selected navigation is a quiet gold tint and not a filled gold control; idle navigation is text and not its own card surface; the filled gold role exists once and is the commit-or-enter action; a surface with no such action exposes no filled gold role; a second surface behind an open front surface exposes no filled gold role; secondary actions are text; teal is not among the chrome roles; warning and error are status roles and are not the gold brand role; a source color is accepted as a source color and is not a chrome role; the three type roles name Inter, with the title heavier than the body and the meta smaller than the body; the system exposes no light palette.

Shell wiring follows those roles. It is not a second automated seam.

## Out of Scope

- Restyling the **MeetingStage**, or skinning Teams, Meet, Jitsi, or any other provider page.
- A Teams layout: narrow icon rail, unlabeled navigation, or a Fluent purple skin.
- A light theme, or a second brand accent.
- Redesigning the calendar grid, the chat transcript, or the structure of **Settings** forms.
- New sections, removed sections, or a change to what the **Context** filter, the command palette, or join and save do.
- Rewriting **InterfaceLanguage** copy.
- A GPUI render test, a pixel snapshot, or the Hub controller as the test seam for chrome.
- Replacing gpui-kit's dark theme mode with this system.

## Further Notes

- Glossary: **Hub**, **Today**, **Context**, **MeetingStage**, **CalendarSource**, **Settings**, **InterfaceLanguage**.
- ADR-0017 records why the shell is not a Teams clone. ADR-0002 records why the shell stays GPUI.
- Tickets `01`–`07` are done on `feat/hub-surface-system`.
