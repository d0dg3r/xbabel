# 12: An answer in a Google InvitationCalendar keeps the attendees

**What to build:** Accept and Maybe on an **Invitation** event in a Google **InvitationCalendar** change only the IMAP login's attendee entry. Today they go through `rsvp_google_event`, which PATCHes `attendees` with one entry named by the Google login, and Google replaces the whole list. Read the event, edit that one entry, write it back (as [05](05-caldav-rsvp-keeps-the-event.md) does for CalDAV). Also answer a merged **UnifiedEvent** whose Google copy is not its first source: today its Google event id is unknown and the answer fails. See [08](08-answering-an-invitation.md).

**Blocked by:** 08

**Touches:** `crates/xbabel-calendar/src/google.rs`, `crates/xbabel-calendar/src/sync.rs`, `crates/xbabel-app/src/controller/invitation_answer.rs`

**Status:** ready-for-agent

- [ ] `xbabel-calendar`: an answer on a Google event with an organizer and three attendees sends all three back, with only the owner's `responseStatus` changed, where the owner is the IMAP login, not the Google login.
- [ ] `HubController`: Accept on a merged **UnifiedEvent** whose Google **InvitationCalendar** copy is its second source finds that copy (by iCalUID) and answers there.

## Comments

- 2026-12-12: Cut from the open points of 08. Google Decline already works (`decline_google_event`).
