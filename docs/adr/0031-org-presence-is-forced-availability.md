# Org Presence Is Forced Availability

[ADR-0027](0027-one-presence-choice-for-publishing-accounts.md) is the tray rule. The wire is this: a connected Teams Org **Account** publishes **Presence** through chatsvc `PUT …/me/forceavailability/` on the one `TeamsOrgLibraryPresence` the **Hub** already calls. The choice is forced Available, Busy, Away, or Offline, with no expiration, and it stays on the **Account** until the next choice, including after the **Hub** exits. Available means forced available. The **Hub** does not store the choice.

## Considered Options

- **Microsoft Graph presence:** rejected. Org already reads **Presence** through chatsvc. A second transport for the same **Account** would split the **Session**.
- **Personal, the page bridge, Slack, Matrix, and other providers in this slice:** rejected. Personal **Presence** stays unresearched. The others keep refusing a choice.
- **Clearing the force when the Hub quits, or treating Available as automatic:** rejected. After a restart the mark follows what the **Account** reports, so the server still holds the choice.
- **Publishing InCall, a status note, or a work location:** rejected. InCall is the tray lock while a **Hub** **Call** is up. Notes and location are not this choice.
- **An optimistic mark, or a second read that can veto a successful PUT:** rejected. The mark moves when the PUT succeeds, and the provider caches the value it sent.
- **Writing the read back on startup, or re-sending after a Session gap:** rejected. A read only fills the mark. A PUT happens when the person picks, or when a **Hub** **Call** ends on an agreement. A **Session** drop clears the remembered tray choice and does not catch up.
- **Driving the topbar from this cache:** rejected. The badge keeps its current source.

## Consequences

- The provider accepts a choice only after one read of its own **Presence** on that **Session**. The Offline placeholder accepts nothing. An unknown status is a failed read. Do not disturb still reads as Busy. Be right back and Out of office still read as Away. Those values are never sent. Offline is sent as Offline with activity OffWork. The body omits an expiration. The empty PUT that clears a force is never sent.
- A read of InCall leaves the menu unlocked and unmarked. Only a **Hub** **Call** locks it. When that **Call** ends, the **Hub** PUTs the agreement from before it, including an agreement that came only from a read, so a read of Available becomes forced Available. A read of InCall is not an agreement, and the **Call** end writes nothing.
- Every click sends, including the same value again. One rejecting **Account** leaves the others on the choice. If every targeted **Account** rejects it, the mark returns to the previous agreement, or to no mark. The topbar is unchanged. Configuration gains no **Presence** field. No new glossary term.
- If the **Session** is gone when a **Call** ends, the restore is dropped. The next **Session** reads once and does not repeat the old choice.
- Since 2026-12-31 a Teams Personal **Account** with a live page takes the choice too, through `teams.live.com/ups/global/v1/me/forceavailability/` with the same body. Upstream researched that endpoint; the page adds the token. The tray marks a choice only while Org and Personal agree, so a Personal **Account** that reads Offline takes the mark away until the next choice.
