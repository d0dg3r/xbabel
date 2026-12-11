# 03: Mail invitations into an assigned CalendarSource

**What to build:** An invitation that arrives as a mail (iCalendar `METHOD:REQUEST`) in a **MailSource** becomes a **UnifiedEvent** in a **CalendarSource** the owner assigns to the receiving address, and the owner can answer it (Accept, Maybe, Decline) from the **Hub**. Owner's words: assign a calendar to every **Account** that brings none. See [spec](../spec.md).

**Blocked by:** None (design first).

**Touches:** to be named after the design session

**Status:** needs-triage

- [ ] Design session (`/grill-with-docs`) settles: which **CalendarSource** receives the invitation (a per-address assignment in Settings, or the default **CalendarSource** of the **Context**), whether the answer goes back by mail (iTIP `METHOD:REPLY` via SMTP) or only into the **CalendarSource**, and how an invitation that later arrives a second time (update, cancel) is matched.
- [ ] Slices are cut from that session into this spec.

## Comments

- 2026-12-12: The Teams meeting «Test» from the Teams Org **Account** invited owner@example.com. That address has a Microsoft account without a calendar (see 02), an IMAP **MailSource** and an iCloud CalDAV **Account** (`caldav-1`, username owner@example.com, calendar «Arbeit»). The invitation reached only the mailbox. Not checked yet: whether the mail carries a `text/calendar` part, and whether iCloud would accept the event by CalDAV (scheduling inbox) instead.
