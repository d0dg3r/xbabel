# 05: CalDAV RSVP keeps the event

**What to build:** An RSVP on a CalDAV event changes only the `PARTSTAT` of the owner's own `ATTENDEE` and keeps everything else of the stored event. Today `rsvp_caldav_event` (`crates/xbabel-calendar/src/caldav.rs`) PUTs a VEVENT built from uid, title and times with one `ATTENDEE` line, so description, location, organizer and the other attendees on the server are lost. The parser also reads the `PARTSTAT` of the first `ATTENDEE`, not the owner's. See [spec](../spec.md) and the [design answer in 03](03-mail-invitations-into-an-assigned-calendar.md#answer).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-calendar/src/caldav.rs`, `crates/xbabel-calendar/src/ics.rs`

**Status:** ready-for-agent

- [ ] `xbabel-calendar`: setting the `PARTSTAT` of `owner@example.com` in a stored VEVENT with an `ORGANIZER`, two `ATTENDEE`s, `DESCRIPTION` and `LOCATION` yields the same VEVENT with only that `ATTENDEE`'s `PARTSTAT` changed.
- [ ] `xbabel-calendar`: an RSVP on a CalDAV **CalendarSource** GETs the stored event and PUTs the edited copy back (with `If-Match` on its ETag when one is known), not a VEVENT rebuilt from the **UnifiedEvent**.
- [ ] `xbabel-calendar` `parse_ics_events`: the RSVP status of a VEVENT with several `ATTENDEE`s is the `PARTSTAT` of the `ATTENDEE` whose address equals the **CalendarSource** username, and none when no `ATTENDEE` matches.
