# 03: Mail invitations into an assigned CalendarSource

**What to build:** An invitation that arrives as a mail (iCalendar `METHOD:REQUEST`) in a **MailSource** becomes a **UnifiedEvent** in a **CalendarSource** the owner assigns to the receiving address, and the owner can answer it (Accept, Maybe, Decline) from the **Hub**. Owner's words: assign a calendar to every **Account** that brings none. See [spec](../spec.md).

**Blocked by:** None (design first).

**Touches:** to be named after the design session

**Status:** done

- [x] Design session (`/grilling`, 2026-12-12) settles: which **CalendarSource** receives the invitation (a per-address assignment in Settings, or the default **CalendarSource** of the **Context**), whether the answer goes back by mail (iTIP `METHOD:REPLY` via SMTP) or only into the **CalendarSource**, and how an invitation that later arrives a second time (update, cancel) is matched.
- [x] Slices are cut from that session into this spec: [05](05-caldav-rsvp-keeps-the-event.md), [06](06-new-invitations-into-the-invitation-calendar.md), [07](07-invitation-updates-and-cancels.md), [08](08-answering-an-invitation.md), [09](09-invitation-reply-by-smtp.md).

## Comments

- 2026-12-12: The Teams meeting «Test» from the Teams Org **Account** invited owner@example.com. That address has a Microsoft account without a calendar (see 02), an IMAP **MailSource** and an iCloud CalDAV **Account** (`caldav-1`, username owner@example.com, calendar «Arbeit»). The invitation reached only the mailbox. Not checked yet: whether the mail carries a `text/calendar` part, and whether iCloud would accept the event by CalDAV (scheduling inbox) instead.

## Answer

Settled with the owner on 2026-12-12 (every recommendation accepted):

- **Which mailboxes:** only IMAP **MailSource**s with an **InvitationCalendar**. Exchange and Gmail mailboxes have their own calendar that already takes their invitations. Without an **InvitationCalendar** nothing happens.
- **Assignment:** on the mail **Account** card in Settings, «Einladungen eintragen in: […]». The default **CalendarSource** of the **Context** is offered, but only the owner's confirmation turns it on. Any writable CalDAV or Google **CalendarSource** can be chosen.
- **Detection:** INBOX only. An **Invitation** is a mail with an inline `text/calendar` part or an `.ics` attachment carrying `METHOD:REQUEST` or `METHOD:CANCEL`; other iCalendar files are ignored. Only events that have not ended count. When the assignment is turned on, the last 30 days are searched, afterwards only new mail. The mail itself stays untouched.
- **Writing:** at once, as «offen» (`PARTSTAT=NEEDS-ACTION`), as a full event in the real **CalendarSource**: organizer, every attendee, description, location, meeting link. So it shows on the phone and the Mac too. No extra notification; it shows dashed in the calendar and in Today's agenda.
- **«You» in the Invitation:** the attendee whose address equals the IMAP login. If no attendee matches (an alias), the event is still written; its inspector says «Diese Einladung nennt dich nicht als Teilnehmer» and offers no answer.
- **Updates:** a later `REQUEST` with the same UID updates the event. A new date or time sets it back to «offen»; a text-only change keeps the answer. `CANCEL` removes the event.
- **Answer:** Accept and Maybe change only the owner's own `ATTENDEE` entry; Decline removes the event from the **InvitationCalendar**. A second delivery sends the answer to the organizer as an iTIP `METHOD:REPLY` mail over SMTP: host taken from the IMAP host, port 587 with STARTTLS, IMAP login and keyring password, host overridable in Settings, sender the **Account**'s address.
- **One event, not two:** when the owner is organizer (Org) and invitee (Personal) at once, the existing merge by iCal UID keeps one **UnifiedEvent** with both **CalendarSource**s; the answer applies to the invitee copy.
- **Order:** 05 (CalDAV RSVP keeps the event) before 06–08 (**Invitation**s into the **InvitationCalendar**), 09 (reply by SMTP) last.

Facts found before the session: IMAP fetch reads only headers and never parses MIME parts (`crates/xbabel-mail/src/imap_mail.rs`); the **Hub** cannot send mail at all; the iCalendar parser reads no `METHOD`, `ORGANIZER` or `SEQUENCE`; `rsvp_caldav_event` writes back a stripped VEVENT (see 05).
