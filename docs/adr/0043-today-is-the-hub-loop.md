# Today Is the Hub Loop

A fresh **Hub** start opens **Today**. The first glance is the live **Call** or **MeetingStage**, the next joinable **UnifiedEvent**, the local day's agenda, and the rows that need a reply: every unread Direct **Conversation**, and a Group, **MeetingChat**, or **Channel** only when its **Provider** reports a mention or a reply to the user. Opening a row marks it read and opens a focused stream with the composer; the browse list does not have to sit beside it. The messenger shell — rail first, then Chats, Groups, or Channels — is no longer the way the day starts.

## Considered Options

- **Another visual pass on the current shell:** rejected. Icon rail, list, stream, and inspector already read as another messenger. Craft passes did not change that.
- **Keep Today as a dashboard that jumps into Chats:** rejected. A click that lands in the Chats section fails the loop: see what matters, join or reply, return.
- **Put every unread Group and Channel on Today:** rejected. A noisy **Channel** would bury the day. Unread without a mention or a reply to the user stays a count on the browse surface.
- **Treat an `@word` in the latest line as a mention:** rejected. That scan is not a **Provider** report that the user was mentioned or answered.
- **Cap Today at five unread rows and a jump to Chats:** rejected. The sixth row must not force the messenger section.
- **Reply inside the Today list:** rejected. The list stays a glance; the reply happens in the focused stream.
- **Always return to Today after a Call:** rejected. An incoming **Call** is a banner over the open surface; hangup returns there. **Today** only if nothing else was open.
- **Restore the last Chats, Groups, or Channels section on launch:** rejected. A fresh start is **Today**. The tray shows the surface that was open when the window was hidden.
- **Drop the browse surfaces:** rejected. Full lists, search, history, dial, drafts, people, calendar grid, and **Settings** stay the second step. **Today** and the **Command Palette** are the primary path. Whether the icon rail stays was a layout question for a prototype; [ADR-0044](0044-today-loop-layout-is-companion.md) drops it.
- **Fold mail into this change:** rejected. The rudimentary mail client stays its own effort ([ADR-0040](0040-rudimentary-mail-client-in-the-hub.md)).

## Consequences

- [ADR-0014](0014-today-landing-section.md) still decides that **Today** is the landing section and that the calendar grid stays separate. Its unread column of **Conversation**s only, and a click that opens Chats, are superseded.
- [ADR-0029](0029-chats-groups-and-channels-rail.md) still decides three browse lists. Its launch restore of the last of those icons is superseded. **Today** lists a **Channel** only under the mention or reply rule above.
- [ADR-0023](0023-icon-rail.md) no longer decides that a rail is how the day starts. [ADR-0044](0044-today-loop-layout-is-companion.md) drops the rail.
- A visible **Today** target and a shortcut always open **Today**. Esc from a stream opened on a browse list returns to that list first.
- The composer still names the **Account** and **Provider**. The inspector on a focused stream stays closed until asked.
- `+ Event` on **Today** opens the same editor as Calendar. **Today** still has no editor of its own.
- News and Quick Links stay on **Today**, below the first glance. A **DraftProposal** is a compact line on **Today**; Accept stays human.
- Desktop chat notice opens the same focused stream as the **Today** row. A reminder notice opens **Today** and that **UnifiedEvent**. **QuietHours** stay.
- Palette «Join next meeting» stays as [ADR-0014](0014-today-landing-section.md) left it.
- The first delivery is this loop. Calendar interiors, **Settings** forms, and **MeetingStage** skin stay out. Layout of **Today**, the focused stream, and the dropped rail is [ADR-0044](0044-today-loop-layout-is-companion.md).
