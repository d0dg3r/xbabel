# Feature Spec: Account Calendars

**Status:** ready-for-agent

## Problem Statement

On 2026-12-11 the owner created a Teams meeting «Test» with the Teams Org **Account** «TH» and invited owner@example.com. The owner expected to see the meeting twice: once in the Org calendar (organizer) and once for owner@example.com (invitee). The **Hub** showed it once, under the wrong name, and could not answer it.

Three separate causes:

1. **Two CalendarSources share one id.** `~/.config/xbabel/config.toml` holds `src-teams-14` twice, once for `teams:personal:4` («owner@example.com Kalender») and once for `teams:org:4` («<Org> Calendar»). The **UnifiedEvent** «Test» is stored with source `src-teams-14` and **Account** `teams:org:4`. The **Hub** looks up the source by id, finds the Personal entry first, shows the event under «owner@example.com Kalender», and sends Accept to `teams:personal:4`, which fails with «No live Graph token is active for Teams account teams:personal:4». The ids come from `calendar_sources.len() + 1` in `controller/settings.rs` (`add_teams_account`, CalDAV and Google adds). After an **Account** is removed, the next add repeats an id that is still in use.
2. **A Teams Personal Account has no calendar.** The owner confirmed that the Teams app on the phone shows no calendar for the Personal **Account**. The Personal Teams page never holds a Graph token with calendar rights, so its Outlook/Teams **CalendarSource** has never delivered an event and reports the Graph token error on every sync.
3. **An invitation sent by mail lands nowhere.** The invitation to owner@example.com arrives as a mail in the IMAP **MailSource** owner@example.com. The **Hub** does not turn it into a **UnifiedEvent**, and the owner cannot answer it. The owner suggested assigning a calendar to every **Account** that brings none.

## Solution

1. Every **CalendarSource** id is unique, also after an **Account** is removed and another is added. A config that already holds a duplicate id is repaired when it loads.
2. Adding a Teams Personal **Account** creates no **CalendarSource**. An existing Personal Outlook/Teams **CalendarSource** is removed (or never synced), so the Graph token error disappears.
3. An **Invitation** becomes a **UnifiedEvent** in the **InvitationCalendar** the owner assigns to the receiving IMAP **MailSource**, and the owner can answer it; the answer reaches the organizer by mail. Settled in the [design answer of 03](issues/03-mail-invitations-into-an-assigned-calendar.md#answer).

## Tickets

- [01: Unique CalendarSource ids](issues/01-unique-calendar-source-ids.md) (`done`)
- [02: Teams Personal Account without a CalendarSource](issues/02-teams-personal-without-calendar-source.md) (`done`)
- [03: Mail invitations into an assigned CalendarSource](issues/03-mail-invitations-into-an-assigned-calendar.md) (`done`: design session)
- [04: Unique Account ids and other source ids](issues/04-unique-account-and-source-ids.md) (`done`)
- [05: CalDAV RSVP keeps the event](issues/05-caldav-rsvp-keeps-the-event.md) (`done`)
- [06: New Invitations into the InvitationCalendar](issues/06-new-invitations-into-the-invitation-calendar.md) (`done`)
- [07: Invitation updates and cancels](issues/07-invitation-updates-and-cancels.md) (`done`)
- [08: Answering an Invitation](issues/08-answering-an-invitation.md) (`done`)
- [09: Invitation reply by SMTP](issues/09-invitation-reply-by-smtp.md) (`ready-for-agent`, after 08)
- [10: Invitation times with zones, series and all-day events](issues/10-invitation-times-zones-and-series.md) (`done`)
- [11: The calendar fetch reads zoned times in their zone](issues/11-calendar-fetch-reads-zoned-times.md) (`done`)
- [12: An answer in a Google InvitationCalendar keeps the attendees](issues/12-google-invitation-answer-keeps-attendees.md) (`ready-for-agent`)
- [13: Answers run in the background](issues/13-answers-in-the-background.md) (`ready-for-agent`)
- [14: A sync removes events its CalendarSource no longer holds](issues/14-sync-removes-events-the-source-no-longer-holds.md) (`done`)
- [15: Google and Outlook fetches read every page](issues/15-google-and-outlook-fetch-every-page.md) (`ready-for-agent`)
