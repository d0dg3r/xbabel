# One Presence Choice for Every Account That Can Publish

The tray sets one **Presence** — Available, Busy, Away, or Offline — on every connected **Account** that can publish it. An **Account** that cannot is skipped. The menu shows one mark, and only when those accounts agree. InCall is shown only while a **Call** is up, and the four choices stay locked until the **Call** ends. A **MeetingStage** does not change **Presence**. **QuietHours** are a **Context** window, not a presence value.

## Considered Options

- **A submenu per Account**: rejected. The tray shows one availability, not a list of accounts.
- **Do not disturb as its own value**: rejected. Teams Do not disturb already arrives as Busy, and **QuietHours** already keep the **Hub** quiet.
- **Locking Presence during a MeetingStage**: rejected. InCall belongs to a **Call**.

## Consequences

- The value from before the **Call** is remembered only in the running **Hub**. After a restart the mark follows what the accounts report.
- If one **Account** rejects the choice, the others keep it. If every targeted **Account** rejects it, the mark returns to the previous agreement, or to no mark when there was none.
- The publication method is [ADR-0031](0031-org-presence-is-forced-availability.md). Until that method is implemented, `PresenceProvider` still only observes.
