# The Hub Rail Is Icons

The **Hub** rail shows one icon for each existing section (**Today**, Calendar, Chats, **Calls**, Drafts, **Settings**). The section name appears only as a hint on hover. The **Context** filter stays in the title bar. Navy, gold, Inter, and the six sections stay as [ADR-0017](0017-hub-surface-system.md) left them. This replaces the labeled rail from ADR-0017 and the "labeled rail stays" clause in [ADR-0020](0020-hub-shell-layout-geometry.md).

## Considered Options

- **Keep the labeled rail** (ADR-0017): rejected. The reference shell is an icon rail, and the labels made the rail too wide for that density.
- **Icons plus a short label**: rejected. The reference shows the icon alone.
- **Collapse to icons only when the window is narrow** (the option ADR-0020 rejected): still rejected. The rail is icons at every width. It does not gain labels on a wide window or drop them at a breakpoint.
- **Add sections from the reference** (Agents, MCP, a Teams session browser): rejected. The six **Hub** sections stay.

## Consequences

- ADR-0017 still decides color, type, one filled gold button, and that Calendar, Chats, and **Settings** interiors were a later pass. Only the labeled rail is superseded.
- ADR-0020 still decides fill, max measure, and the hard minimum window. Only the labeled-rail sentence is superseded.
- The title bar keeps the logo, the name xbabel, the command palette, and the **Context** filter (**All**, **Work**, **Personal**). The rail under it is icons only.
- The «six sections stay» clause is superseded by [ADR-0029](0029-chats-groups-and-channels-rail.md), which splits Chats into Chats, Groups, and Channels.
