# 12: An answer in a Google InvitationCalendar keeps the attendees

**What to build:** Accept and Maybe on an **Invitation** event in a Google **InvitationCalendar** change only the IMAP login's attendee entry. Today they go through `rsvp_google_event`, which PATCHes `attendees` with one entry named by the Google login, and Google replaces the whole list. Read the event, edit that one entry, write it back (as [05](05-caldav-rsvp-keeps-the-event.md) does for CalDAV). Also answer a merged **UnifiedEvent** whose Google copy is not its first source: today its Google event id is unknown and the answer fails. See [08](08-answering-an-invitation.md).

**Blocked by:** 08

**Touches:** `crates/xbabel-calendar/src/google.rs`, `crates/xbabel-calendar/src/sync.rs`, `crates/xbabel-app/src/controller/invitation_answer.rs`

**Status:** done

- [x] `xbabel-calendar`: an answer on a Google event with an organizer and three attendees sends all three back, with only the owner's `responseStatus` changed, where the owner is the IMAP login, not the Google login.
- [x] `HubController`: Accept on a merged **UnifiedEvent** whose Google **InvitationCalendar** copy is its second source finds that copy (by iCalUID) and answers there.

## Comments

- 2026-12-12: Cut from the open points of 08. Google Decline already works (`decline_google_event`).
- 2026-12-12: Done on `ticket/account-calendars-12`.

  **Provider.** New `xbabel_calendar::google::answer_google_event(api_base, calendar_id, token, event_id, owner_address, status) -> Result<Invitation, String>`: `events.get`, then `events.patch` with the whole `attendees` array as Google returned it (every field of every entry kept, `self` included), only the `responseStatus` of the entry whose `email` is the owner (case ignored) changed. No attendee is the owner: error, no write. `sync::answer_invitation_on_source` sends a Google **InvitationCalendar** there (before it went through `rsvp_on_source` → `rsvp_google_event` with the Google login). Without a usable href (a merged **UnifiedEvent** whose Google copy is not its first source) the event id comes from `find_google_event_by_ical_uid` (07); no event with that iCalUID is an error.

  **Reply for Google (09's open point).** Cheap, so done: `answer_google_event` hands back the event read as an `Invitation` (`iCalUID` → `uid`, `sequence`, organizer email and `displayName`, attendees with `responseStatus`, summary, description, location, times via `parse_google_times`, all-day dates, `start.timeZone`; `raw_ics` empty). `answer_invitation_on_source` now returns `Result<Option<Invitation>, String>`: CalDAV parses the stored text there (`parse_stored_invitation`, moved from the Hub), Google gives the event's `Invitation`. `HubController::send_invitation_reply` takes the `Invitation`; Decline still parses the text `decline_on_source` hands back. Accept and Maybe on a Google **InvitationCalendar** now send the iTIP REPLY like CalDAV does.

  **Tests.**
  - calendar `google_invitation_answer` (new file, Provider seam through `answer_invitation_on_source`): `a_google_answer_sends_every_attendee_back_with_only_the_imap_logins_answer_changed` (checkbox 1; the IMAP login is `owner@example.com`, stored as `Owner@Example.com`, the Google login `owner.private@example.com` is the third attendee with `self: true` and stays `needsAction`)
  - app `controller::tests::google_invitation_answer` (new file, Hub through `rsvp_selected_event`): `accepting_a_merged_invitation_finds_the_google_copy_by_its_ical_uid` (checkbox 2), `accepting_a_google_invitation_replies_with_the_identity_google_holds` (the reply)

  Each was RED first: the Provider test timed out waiting for the PATCH (the old path sent token + one PATCH), the merged test saw the answer at `/events/inv-1@example.com` (the UID used as the event id), the reply test saw no reply.

  **Open.**
  - A plain RSVP (not an **Invitation** event) on a Google **CalendarSource** still goes through `rsvp_google_event`, which PATCHes `attendees` with one entry (the Google login) and so drops every other attendee. Same fix would apply (`answer_google_event` with the Google login); not part of this ticket.
  - Decline on a Google **InvitationCalendar** still sends no reply: `decline_google_event` deletes without reading the event first (one GET before the DELETE would give the `Invitation`).
  - The Google `PATCH` carries no `If-Match` on the event's `etag`; an answer racing a change on Google overwrites the attendees read a moment before.
  - The answer still runs on the click: [13](13-answers-in-the-background.md).
