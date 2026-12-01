# Today Is the Hub Landing Section

**Today** is its own **Hub** section and the surface shown when xbabel opens. It keeps the local day's **UnifiedEvent**s, the next joinable **UnifiedEvent** (or a live **Call** / **MeetingStage**), and unread **Conversation**s visible at once. The full calendar grid, chat threads, and call surface stay separate sections.

## Considered Options

- **Fold the three regions into the Calendar section**: rejected because the day/week/month grid is the work surface, and folding **Today** into that grid would compete with it.
- **Keep Calendar as the section shown on open and add side strips**: rejected for the same reason. **Today** is the default, the grid is one click away.
- **Prototype layouts** (`spikes/today-variants`): **A Spalten** won. The slot sits above the day's agenda; unread **Conversation**s are a column on the right. **B Zeitstrahl** (hour spine, unread footer) and **C Bühne** (unread as the primary Hub section) were rejected.

## Consequences

- Rail label «Heute», directly above Calendar. Palette command «Heute» opens **Today**. The Heute control inside Calendar only moves that grid to the local day.
- Palette «Join next meeting» stays global: it may join tomorrow's event and still switches to Calendar. The **Today** slot joins only today's candidate and does not change section.
- Creating or editing a **UnifiedEvent** stays in the Calendar editor. **Today** has no editor.
- A live **Call** or **MeetingStage** occupies the slot even when its **Account** is outside the active **Context**. Agenda, unread **Conversation**s, and the next **UnifiedEvent** follow the filter.
