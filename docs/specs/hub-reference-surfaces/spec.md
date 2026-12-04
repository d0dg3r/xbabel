# Feature Spec: Hub Reference Surfaces

**Status:** ready-for-agent

## Problem Statement

The **Hub** is dark, in Inter, and gold on navy, and it still does not sit like the reference the user works in every day. Chats are a text column with no bubbles and no **CodeBlock**. The rail is a labeled list. **Settings** stops at **Account**s, Hub, **Babelfish**, and **HubBackup**, so call devices, notification sounds, startup, and sync have nowhere to live. **Calls** has a live cockpit and no idle history or **SpeedDial** that can tell two **Account**s apart. The calendar section does not show a week the way the reference does. The user wants that density and structure, in the **Hub**'s own colors.

## Solution

One program, four deliveries, on the existing **Hub**. Navy and gold stay the only brand colors (ADR-0017). The rail becomes icons for the same six sections (ADR-0023). The title bar keeps the logo, the name xbabel, the command palette, and the **Context** filter.

Chats comes first. The list keeps the **Account** badge and, for a Direct, the other **Participant**'s email, and adds an avatar or initials, a preview, and a time. In the open **Conversation** or **Channel**, the user's own messages sit on the right in a quiet gold wash, and everyone else's sit on the left on the card surface. A **CodeBlock** is its own part of the message and draws as a card: monospace, a language name when known, copy, and muted syntax colors. Filled gold stays the one action that commits or enters.

**Settings** keeps the **Account** studio. Geräte, Benachrichtigungen, Start, and Sync are further entries, each a flat page of sections, switches, and choices, not a second master-detail. They hold the call devices, notification sound, startup, and sync interval plus time zone that the settings program had queued.

Idle **Calls** comes next: a dial field, a history with All / Missed / Incoming / Outgoing, and **SpeedDial**. Every row shows the **Account** badge. The field asks which **Account** places the **Call** only when more than one **Account** in the active **Context** can place it. A **SpeedDial** remembers its **Account**. A live **Call** stays in the cockpit, and only one **Call** runs at a time.

The calendar week comes last: a mini-month, the source list, a week grid, and a today line in gold. A **UnifiedEvent** keeps its **CalendarSource** color.

## User Stories

1. As a user, I want the rail to show only an icon for **Today**, Calendar, Chats, **Calls**, Drafts, and **Settings**, so that the shell matches the reference density.
2. As a user, I want those six sections and no others, so that Agents, MCP, and a Teams session browser do not appear.
3. As a user, I want the section name only when I point at an icon, so that the rail itself has no labels.
4. As a user, I want the pointed-at name in the active **InterfaceLanguage**, so that German and English stay apart.
5. As a user, I want the active icon in the quiet gold tint, so that selection is visible without a filled gold control.
6. As a user, I want an inactive icon with no card behind it, so that the rail stays a list of icons on navy.
7. As a user, I want the Chats icon to keep its unread count when that count is greater than zero, so that unread **Conversation**s are still visible from any section.
8. As a user, I want the title bar to keep the logo, the name xbabel, the command palette, and the **Context** filter, so that search and **All** / **Work** / **Personal** stay where they are.
9. As a user, I want the title bar's name to stay readable when the rail is only icons, so that the name is not clipped to the rail width.
10. As a user, I want the Chats list to keep each row's **Account** badge, so that two **Account**s on one **Hub** stay distinct.
11. As a user, I want a Direct row to keep the other **Participant**'s email when it is known, so that two people with the same display name stay distinct.
12. As a user, I want a row to show an avatar when the **Provider** already supplied an image, so that a known face is visible.
13. As a user, I want initials from the row title when no image was supplied, so that the row still has a mark.
14. As a user, I want the row preview to be the latest message text, so that I can scan the list without opening it.
15. As a user, I want a latest message that is only a **CodeBlock** to preview its language name, or a short label when no language is known, so that raw markup never appears in the list.
16. As a user, I want the row to show the time of that latest message, so that I can see which **Conversation** moved last.
17. As a user, I want the open **Conversation** to place my messages on the right and other people's messages on the left, so that a back-and-forth reads like the reference.
18. As a user, I want the same left and right placement in a group **Conversation** and in a **Channel**, so that my own messages stay on the right there too.
19. As a user, I want my messages on a quiet gold wash on navy, so that they are mine without becoming a filled gold button.
20. As a user, I want other people's messages on the card surface, one step on the navy family, so that a card is not a second brand color.
21. As a user, I want no filled gold button in the message column, so that gold still means the action that commits or enters.
22. As a user, I want a fenced block in a message body to become a **CodeBlock**, so that the source is not shown as ordinary prose.
23. As a user, I want a Teams `<pre>` or `<code>` region to become a **CodeBlock**, so that a code message from Teams arrives as a card.
24. As a user, I want the words around that block to stay the message text, so that a sentence before or after the code is still readable.
25. As a user, I want several fenced blocks in one message to become several **CodeBlock**s, in order, so that none of them is dropped.
26. As a user, I want the **CodeBlock** to keep its source text, so that what was sent is what I read.
27. As a user, I want the language name on the card when it is known, so that I can see which language the block claimed.
28. As a user, I want no language name when none is known, so that the card does not invent one.
29. As a user, I want the source in monospace, so that indentation survives.
30. As a user, I want muted syntax colors when the language is known, so that structure is visible.
31. As a user, I want those syntax colors to avoid gold, warning, and error, so that they are not a second status or a second brand.
32. As a user, I want plain monospace when the language is unknown, so that an unknown language is still a card.
33. As a user, I want to copy the source text from the card, so that I can paste it elsewhere.
34. As a user, I want that copy control to be text, not a filled gold button, so that copy does not look like the commit action.
35. As a user, I want a message with no code to stay ordinary text in its bubble, so that a short reply does not grow a card.
36. As a user, I want **Settings** to keep **Account**s, Hub, **Babelfish**, and **HubBackup**, so that the studio I already use stays.
37. As a user, I want the **Account** studio to stay master-detail, so that this program does not redraw it.
38. As a user, I want Geräte, Benachrichtigungen, Start, and Sync as further **Settings** entries, so that those jobs have a page.
39. As a user, I want each of those four entries to be one flat page of sections, switches, and choices, so that it matches the reference page and not a second master-detail.
40. As a user, I want each of those controls to apply immediately, so that the page has no extra save button and still only one filled gold button on the front surface when a page already has a commit action.
41. As a user, I want Geräte to offer speaker, microphone, and camera, each defaulting to the system device, so that a **Call** starts on the device I chose.
42. As a user, I want a missing or unknown device choice to mean the system device, so that an older configuration still loads.
43. As a user, I want noise suppression on that page, starting at Auto, so that the choice I already have during a **Call** has a default.
44. As a user, I want music mode on that page, starting off, so that the existing microphone setting has a default too.
45. As a user, I want mirror-self-view on that page, starting on, so that the mirrored picture I already get is the saved default.
46. As a user, I want a **Call** to start with those saved defaults, so that I do not reset them on every **Call**.
47. As a user, I want a change during a live **Call** to last for that **Call** only, so that the saved **HubCallDevices**, noise suppression, music mode, and mirror stay what the page holds.
48. As a user, I want Geräte to list the devices the **Hub** can enumerate, and still offer the system device when the list is empty, so that a missing camera does not blank the page.
49. As a user, I want Benachrichtigungen to offer one **Hub**-wide sound switch, starting on, so that I can silence sounds without a per-event matrix.
50. As a user, I want that switch, when off, to play no sound for an incoming **Call** or a new unread **Conversation**, so that silence is one choice.
51. As a user, I want quiet hours to stay on the Hub card and to keep gating sounds when the switch is on, so that **Work** and **Personal** quiet hours are unchanged.
52. As a user, I want Start to offer opening the **Hub** at login, starting off, so that install does not start the **Hub** by itself.
53. As a user, I want Start to offer which section opens at launch, starting at **Today**, so that I can land on Chats or Calendar instead.
54. As a user, I want those launch sections to be only the six rail sections, so that startup cannot open a section the rail does not have.
55. As a user, I want Sync to offer 5, 15, and 60 minutes, starting at 15, so that calendar and mail sync have one interval.
56. As a user, I want a missing or unknown interval to be 15 minutes, so that an older configuration still syncs.
57. As a user, I want that interval to drive calendar and mail sync only, so that a live Teams **Conversation** is not polled on that clock.
58. As a user, I want Sync to offer the **Hub** time zone as an IANA name, starting at the operating system's zone, so that the week and the **Call** history share one clock.
59. As a user, I want a missing or unknown time zone to use the operating system's zone, so that a bad stored name does not blank the calendar.
60. As a user, I want every new **Settings** label in both **InterfaceLanguage**s, Swiss German and English, so that switching language translates the four pages.
61. As a user, I want **Settings** search to find those labels and open the owning page with the field marked, so that search still reaches a new field.
62. As a user, I want a **HubBackup** to include the four pages' choices and my **SpeedDial**s, so that a restore brings back configuration.
63. As a user, I want a backup that lacks the new fields to restore the defaults above, so that an older backup still imports.
64. As a user, I want idle **Calls** to show a dial field, the history, and **SpeedDial**, so that the section is useful when no **Call** is up.
65. As a user, I want a live **Call** to keep the existing cockpit, so that answer, mute, video, and hangup stay where they are.
66. As a user, I want only one live **Call** at a time, so that a second place replaces nothing silently and the existing single-**Call** rule stands.
67. As a user, I want the history to list past **Call**s with direction, counterpart, time, duration, and the **Account** badge, so that I can see who was called on which **Account**.
68. As a user, I want the filters All, Missed, Incoming, and Outgoing, so that I can narrow that list.
69. As a user, I want Missed to mean an incoming **Call** that ended without being answered, so that a failed outgoing **Call** stays under Outgoing.
70. As a user, I want the active **Context** to hide history rows and **SpeedDial**s from other **Context**s, so that **Work** does not show **Personal**.
71. As a user, I want the latest 100 history rows per **Account**, so that the list stays bounded.
72. As a user, I want history to stay out of a **HubBackup**, so that a backup remains configuration and not a **Call** archive.
73. As a user, I want a phone number in the dial field to offer only enabled SIP **Account**s in the active **Context**, so that a number is not offered to Teams.
74. As a user, I want a name or email in the dial field to offer only call-capable **Account**s in the active **Context** that can reach that person, so that a Teams person is not offered to SIP.
75. As a user, I want the **Call** to go out on the only matching **Account** without an extra step, so that one **Account** stays quick.
76. As a user, I want to pick the **Account** when more than one matches, so that Teams Org and Teams Personal do not guess.
77. As a user, I want no **Call** and a sentence in the active **InterfaceLanguage** when none match, so that a dead end is explained.
78. As a user, I want to save the current target and its **Account** as a **SpeedDial**, so that the next call skips the search.
79. As a user, I want a **SpeedDial** to place its **Call** on the **Account** it stored when that **Account** can still place it, so that the badge and the path agree.
80. As a user, I want a **SpeedDial** whose **Account** is gone or disabled to use the same matching rule as a fresh dial, so that a removed **Account** does not fail in silence.
81. As a user, I want removing an **Account** to remove its **SpeedDial**s, so that a badge cannot point at nothing.
82. As a user, I want the calendar section to show a mini-month, the **CalendarSource** list, a seven-day grid, and a today line, so that the week matches the reference.
83. As a user, I want the today line in gold, so that today is visible without a second brand color.
84. As a user, I want each **UnifiedEvent** to keep its **CalendarSource** color, so that source identity stays on the event.
85. As a user, I want the week to use the **Hub** time zone from Sync, so that a day boundary follows that zone.
86. As a user, I want the **MeetingStage** left as the provider's page, so that this program does not skin Teams, Meet, or Jitsi.

## Implementation Decisions

- **Delivery order.** Rail and Chats first, then the four **Settings** pages, then idle **Calls**, then the calendar week. Later tickets follow that order. The calendar week does not start before Chats.
- **Two existing seams plus the message split.** **HubController** is the behavioral seam: list projection, bubble side, **CodeBlock** on the open message, **Settings** values, history, **Account** matching, and **SpeedDial**. The surface module is the paint seam: icon rail, gold wash, card surface, code-card chrome, flat settings page, week tokens. A single core function splits a raw body into message text plus **CodeBlock** parts. Every **Provider** calls that function. **Provider** crates are not a separate test seam.
- **CodeBlock.** A new message part, alongside file, adaptive card, reaction, and GIF. It carries the source text and an optional language name. Fenced blocks and Teams `<pre>` / `<code>` regions both go through the split. Surrounding words stay the body. The list preview uses the language name, or one short catalog label when the language is absent, never the raw markup.
- **Paint.** Own messages use the existing quiet gold wash. Other messages use the card surface. The code card uses the card surface and monospace for the source. Syntax colors are a muted set and are not gold, warning, or error. Copy is a text action. The active rail icon uses the quiet gold tint. The today line uses gold. None of these is the filled gold role. The title bar's leading cluster is not forced to the rail width token.
- **Settings pages.** Four new areas beside the studio. Controls persist on the Hub configuration with `serde` defaults: system device, noise suppression Auto, music mode off, mirror on, sound on, start-at-login off, launch section **Today**, sync interval 15 minutes, time zone empty meaning the operating system zone. Choices apply immediately. Quiet hours stay on the Hub card. The sync interval schedules calendar and mail sync only. Device defaults are what a **Call** starts with. A change during a live **Call** does not write them back. **HubCallDevices** moves from the Hub card onto this page. The three saved devices keep their existing resolve rules.
- **Idle Calls.** History is a bounded store, 100 rows per **Account**, outside **HubBackup**, same idea as chat history sitting outside a backup. A row records direction, counterpart, start, duration, **Account**, and that **Account**'s **Context**. **SpeedDial** is configuration: label, target, **Account**. It is inside **HubBackup**. Removing an **Account** removes its **SpeedDial**s. Matching uses enabled SIP **Account**s for a number and call-capable **Account**s that can reach a person for a name or email, always inside the active **Context**.
- **Calendar.** The calendar section's stage is the mini-month, the source list, and a seven-day grid. Event color stays the **CalendarSource** color. Day boundaries use the **Hub** time zone.
- **Copy.** New visible strings live in the **InterfaceLanguage** catalog. German is Swiss spelling. No new secret is written to plain disk. Teams tokens stay off plain disk.

## Testing Decisions

A good test asserts observable behavior at the seam the story names. It does not render GPUI, does not read pixels, and does not treat the shell as a second public seam.

- **HubController** covers every story about what the **Hub** shows or decides: rail entries and the unread count, list badge, email, initials, preview, and time, which side a message is on, a **CodeBlock** present on the open message and its copyable source, the four **Settings** values after set, reload, search, and **HubBackup** import, history filters and the **Context** cut, **Account** matching, and **SpeedDial** remember-and-remove. Prior art is the controller tests for Chats, **Settings**, and **Calls**.
- **Surface** covers paint roles and layout tokens only: icon rail rather than a labeled rail, quiet gold wash distinct from filled gold, other-message card surface, code card not filled gold, flat settings page rather than master-detail, seven-day grid and a gold today line. Prior art is the surface role tests and the conversation transcript layout test.
- **The core split** covers fenced input and Teams `<pre>` / `<code>` input becoming ordered **CodeBlock**s with the surrounding words left as text, including several blocks and a block with no language. Prior art is the existing message-part constructors on a chat line.

Shell wiring consumes those results. It is not an automated seam.

## Out of Scope

- A light theme, another font, another accent, or an appearance page. Dark mode, Inter, and gold stay (ADR-0017).
- Agents, MCP, and a Teams session browser.
- Auto framing, brightness, soft focus, a test-call bot, and a diagnostic report. Music mode stays, because it is already a microphone setting.
- A code button in the composer. A fenced body becomes a **CodeBlock** when it is shown.
- Redrawing the **Account** studio, moving quiet hours off the Hub card, or skinning a **MeetingStage**.
- More than one live **Call**, and starting a group **Call** from the idle dial field.
- Putting **Call** history into a **HubBackup**.
- Fetching a new avatar pipeline. The list shows an image only when the **Provider** already supplied one.

## Further Notes

- Glossary: **Hub**, **Today**, **Conversation**, **Channel**, **CodeBlock**, **Participant**, **Account**, **Context**, **Call**, **SpeedDial**, **Settings**, **Babelfish**, **HubBackup**, **CalendarSource**, **UnifiedEvent**, **MeetingStage**, **InterfaceLanguage**, **Provider**, **Session**.
- ADR-0017 stays the color and type decision. ADR-0023 is the icon rail. ADR-0020 stays the fill and max-measure decision. The labeled-rail sentence in both older ADRs is superseded by ADR-0023.
- This spec absorbs settings-program steps 4–7 (call devices, notification sounds, startup, sync interval and time zone) that [`settings-hub-text-size`](../settings-hub-text-size/spec.md) left queued. **HubTextSize** stays that spec. Appearance stays out.
- `docs/HANDOFF.md` is not the work list.
