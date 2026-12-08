# Feature Spec: Obsidian Craft Pass for the Remaining Main Screens

**Status:** done

## Problem Statement

**Today** ([today-obsidian](../today-obsidian/spec.md)) and the **Call** cockpit ([call-cockpit-obsidian](../call-cockpit-obsidian/spec.md)) carry the full **Obsidian Craft** treatment: a section header with a Lucide icon and a count pill, elevated row cards with hover, circular avatars, icon buttons instead of text buttons, and a calm centred icon empty state. The other main screens only got the token swap of [hub-obsidian-craft](../hub-obsidian-craft/spec.md) ticket 06:

- **Personen** is a plain 320px list of text rows: no header, no count, the avatar sits outside the row, directory hits are three loose text controls, and an empty list or an unselected **Person** renders nothing at all.
- **Calendar** steps the period with the text glyphs `◀` and `▶`.
- **Chats**, **Groups**, and **Channels** carry refresh, new chat, and load more as worded text buttons in a 50px header without a section icon or unread total.
- **Settings** lists its areas as text only, without the icon language the rest of the **Hub** uses.

## Solution

Bring those screens onto the **Today** / **Call** cockpit level, using only Obsidian Craft roles from `surface` and view data from `HubController`. No data model, **Provider**, or persistence changes.

1. **Icons:** bundle Lucide `chevron-left`, `chevron-right`, `bell`, `rss`, `power`, and `refresh-cw` (1.5px stroke) and give every **Settings** area one icon through `SettingsArea::icon`.
2. **Personen list:** a header with `Users`, the localized title, a count pill of listed **Person**s, and a `UserPlus` icon button for a new **Person**; rows as elevated cards (34px circular avatar inside the card, name in Medium, mail or phone as a secondary line, hover wash, Champagne active bar); **DirectoryPerson** hits in their own labelled group with icon buttons for chat, **Call**, and add; calm icon empty states for an empty list, for a search without hits, and for the sheet when no **Person** is selected.
3. **Calendar header:** `ChevronLeft` / `ChevronRight` icon buttons around the Today pill instead of text glyphs.
4. **Chats / Groups / Channels header:** a section icon (`MessageSquare`, `Users`, `Hash`), the title, and a Champagne unread pill for that section; refresh, new chat, and load more as icon buttons (`RefreshCw`, `Plus`, `ChevronDown`) that keep the existing labels as tooltips.
5. **Settings navigation:** each area row leads with its icon; the active row adds a 2px Champagne bar.

## Out of Scope

- **Today**, **Calls**, **Drafts** (already polished).
- Light theme, new sections, and keyboard changes.
- GPUI pixel snapshots; tests stay on the `surface` and `HubController` seams (as in [hub-obsidian-craft](../hub-obsidian-craft/spec.md)).

## User Stories

1. As a user, I want **Personen** to open with a header that names the section and counts the listed **Person**s, so that it reads like **Today**.
2. As a user, I want each **Person** row to show the avatar, name, and a mail or phone line inside one hoverable card, so that I can scan the list.
3. As a user, I want **DirectoryPerson** hits grouped under their own label with icon buttons for chat, **Call**, and add, so that directory results do not look like saved **Person**s.
4. As a user, I want a calm message instead of an empty column when there is no **Person**, no hit, or no selection, so that the screen never looks broken.
5. As a user, I want Calendar period stepping to use the same chevron icons as the rest of the **Hub**.
6. As a user, I want **Chats**, **Groups**, and **Channels** to show their section icon and unread total, and their actions as compact icon buttons, so that the list header is as calm as **Today**.
7. As a user, I want every **Settings** area to carry an icon, so that the studio navigation matches the icon rail.

## Tickets

- [01: Lucide icons and Settings area icons](issues/01-icons-and-settings-area-icons.md)
- [02: Personen list header, row cards, and empty states](issues/02-personen-obsidian-list.md)
- [03: Calendar chevron stepping](issues/03-calendar-chevrons.md)
- [04: Chats, Groups, and Channels list header](issues/04-chat-list-header.md)
