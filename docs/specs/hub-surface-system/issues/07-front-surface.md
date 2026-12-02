# 07: Front surface

**What to build:** The command palette, the stage bar, and the reminder banner use the same surface roles as the sections. Only the front surface shows a filled gold button. Opening an editor, a sheet, or the command palette makes that the front surface, and the section behind it no longer shows a filled gold button. Warning and error stay status colors, not a second filled button. The **MeetingStage** stays the provider's own page. Section changes, the **Context** filter, and palette behaviour stay as they are.

**Blocked by:** 02: Today shell, 03: Calendar shell, 04: Chats and Calls shell, 05: Drafts shell, 06: Settings shell

**Status:** ready-for-agent

- [ ] The command palette, the stage bar, and the reminder banner use the shared type, card, and button roles.
- [ ] While an editor, a sheet, or the command palette is open, it is the only surface that may show a filled gold button.
- [ ] The section behind that overlay shows no filled gold button for as long as the overlay is open.
- [ ] A surface with no commit-or-enter action shows no filled gold button.
- [ ] Warning and error on these chrome pieces are status colors, not a filled gold button.
- [ ] The **MeetingStage** is unchanged and still shows the provider's page.
- [ ] Changing section, filtering by **Context**, and using the palette still do what they do today.
