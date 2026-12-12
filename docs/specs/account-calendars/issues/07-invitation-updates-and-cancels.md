# 07: Invitation updates and cancels

**What to build:** A later **Invitation** for an event already in the **InvitationCalendar** (same UID) updates it, and a `METHOD:CANCEL` removes it. A new date or time sets the owner's answer back to «offen»; a text-only change keeps it. See [design answer in 03](03-mail-invitations-into-an-assigned-calendar.md#answer).

**Blocked by:** 06

**Touches:** `crates/xbabel-app/src/controller/hub_sync.rs`, `crates/xbabel-calendar/src/ics.rs`

**Status:** done

- [x] `HubController`: a `REQUEST` with the same UID and a higher `SEQUENCE` and a new start time updates the stored event and sets the owner's `PARTSTAT` to `NEEDS-ACTION`.
- [x] `HubController`: a `REQUEST` with the same UID that changes only the summary or description keeps the owner's `PARTSTAT`.
- [x] `HubController`: a `REQUEST` with a `SEQUENCE` lower than the stored one changes nothing.
- [x] `HubController`: a `CANCEL` with that UID removes the event from the **InvitationCalendar**.

## Comments

- 2026-12-12: Done on `ticket/account-calendars-07`.

  **Where it lives.** The scan loop `xbabel_mail::run_invitation_scans` now sends a `REQUEST` to `write_invitation_to_source` and a `CANCEL` to the new `xbabel_calendar::invitation_write::cancel_invitation_in_source(source, secrets, invitation) -> Result<bool, String>` (`false`: no event with that UID, nothing to do). Both only for events that have not ended, as in 06. The **Hub** side (`controller/invitations.rs`, `hub_sync.rs`) needed no change: it already hands the scans out and keeps the marks. A failed update or delete is an error of the scan, so the old mark stays and the next sync reads the mail again (06 semantics).

  **The rule** (`answer_after_update`, shared by CalDAV and Google): a lower `SEQUENCE` than the stored one leaves the event alone; same or higher replaces it with the new **Invitation** (no `METHOD`). The owner's stored `PARTSTAT` is carried into the new text while start and end (as epoch seconds from the same parser) stay; a new date or time sets `NEEDS-ACTION`. Same `SEQUENCE` also replaces, so a mail read twice keeps the owner's answer.

  **CalDAV.** Still the create-only PUT first (06's request order is unchanged for a new UID). On 412: `caldav::fetch_caldav_object` (GET, `CalDavObject { etag, ics }`, 404 is `None`), then `caldav::replace_caldav_object` (PUT with `If-Match: <etag>`). The stored `SEQUENCE`, times and owner `PARTSTAT` come from `ics::parse_stored_invitation`, the **Invitation** parser reading a text without `METHOD` as the `REQUEST` it came from. A stored object the parser cannot read is replaced with the answer open. CANCEL: GET for the ETag, then `caldav::delete_caldav_object` with `If-Match`; 404 on the GET is "nothing to remove".

  **Google.** Now `SEQUENCE`-aware: `google::find_google_event_by_ical_uid` (`events.list?iCalUID=`, `GoogleStoredEvent { event_id, sequence, start/end, attendees with responseStatus }`) runs before anything else. None: `events.import` as in 06. Found: lower `SEQUENCE` leaves it; otherwise `google::update_google_event` (`events.update`, PUT, same body as the import, the owner's `responseStatus` from the rule). CANCEL: lookup, then `google::delete_google_event`. 06's test `a_google_invitation_calendar_imports_the_event_with_its_people_and_link` got the lookup answer (`{"items": []}`) in its mock; its assertions are unchanged.

  **Tests.**
  - app `controller::tests::invitation_updates` (drives `begin_hub_sync`, `run_invitation_scans`, `apply_invitation_scans` like 06, against a CalDAV mock that keeps its objects and honours `If-None-Match`/`If-Match`): `a_higher_sequence_with_a_new_start_time_updates_the_event_and_reopens_the_answer`, `a_change_to_the_description_alone_keeps_the_owners_answer`, `an_invitation_with_a_lower_sequence_changes_nothing`, `a_cancel_with_that_uid_removes_the_event_from_the_invitation_calendar`, `a_cancel_for_a_uid_the_calendar_does_not_hold_does_nothing`
  - calendar `invitation_write` (Provider seam, Google): `a_google_invitation_calendar_holding_the_uid_updates_the_event_and_reopens_the_answer`, `a_google_update_that_keeps_the_times_keeps_the_owners_answer`, `a_google_invitation_with_a_lower_sequence_writes_nothing`, `a_google_cancel_deletes_the_event_with_that_uid`

  Green on the first run (guard, no RED): `a_cancel_for_a_uid_the_calendar_does_not_hold_does_nothing`, because the CANCEL slice before it already GETs first for the ETag.

  **Small edits outside the Touches line.** `controller/tests/invitations.rs`: `InvitationHub`, `hub_with_inbox_and_caldav`, `inbox_with`, `sync_invitations` became `pub(super)` for the sibling test module. `hub_sync.rs` was not touched.

  **Open.** A `CANCEL` does not compare `SEQUENCE` (an older cancel still removes a newer event). The Google path is tested at the Provider seam only, not through the **Hub** (the checkboxes name CalDAV-backed **Hub** behaviour). The times comparison inherits 06's open points (`TZID` read as UTC, series, all-day), see ticket 10. An updated event shows after the next calendar fetch of that **CalendarSource**.
