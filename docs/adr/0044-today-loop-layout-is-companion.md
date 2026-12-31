# Today Loop Layout Is the Companion

**Today** is an interrupt band, then the day's agenda as a film, then the reply-needed rows. Opening a row keeps a compact **Today** companion beside the focused stream. The nine-icon rail does not remain. Browse jobs stay reachable from the title-bar overflow and the **Command Palette**. Prototype `spikes/today-loop` variant **C Begleiter** won.

## Considered Options

- **A Blatt:** rejected. One scrolling sheet without a rail made the loop work, but leaving the stream hid the rest of the day.
- **B Leiste:** rejected. A quiet icon rail plus a reply-first **Today** still started the eye on messenger chrome.
- **C Begleiter:** chosen. The first glance is the day interrupt, and the stream keeps remaining **Today** work beside it without a browse list.
- **Keep ADR-0014 variant A Spalten:** rejected. Slot, agenda, and unread column still read as the old landing dashboard, and a click no longer opens Chats.

## Consequences

- [ADR-0043](0043-today-is-the-hub-loop.md) still decides the loop. This ADR only settles layout.
- [ADR-0014](0014-today-landing-section.md) layout **A Spalten** is superseded. **Today** stays the landing section; the calendar grid stays separate.
- [ADR-0023](0023-icon-rail.md) no longer decides a rail for the **Hub** shell. If a later pass restores icons, that ADR still decides icon-only.
- [ADR-0029](0029-chats-groups-and-channels-rail.md) still decides three browse lists. Those lists are no longer rail icons.
- A visible **Today** target and a shortcut stay in the title bar. The companion is remaining **Today** work, not a browse list. Esc from a stream opened on a browse list still returns to that list first.
- The inspector on a focused stream stays closed until asked.
