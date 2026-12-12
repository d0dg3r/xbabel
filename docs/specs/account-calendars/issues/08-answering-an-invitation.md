# 08: Answering an Invitation

**What to build:** In the event inspector, Accept and Maybe on an **Invitation** event change only the owner's own `ATTENDEE` in the **InvitationCalendar**, Decline removes the event there, and an **Invitation** that does not name the owner says so and offers no answer. When the owner is also the organizer in another **CalendarSource** (one merged **UnifiedEvent**), the answer goes to the **InvitationCalendar** copy. See [design answer in 03](03-mail-invitations-into-an-assigned-calendar.md#answer).

**Blocked by:** 06

**Touches:** `crates/xbabel-app/src/controller/calendar.rs`, `crates/xbabel-app/src/controller/catalog_calendar/inspector.rs`, `crates/xbabel-app/src/ui_calendar/inspector.rs`

**Status:** done

- [x] `HubController`: Accept on an **Invitation** event sets the owner's `PARTSTAT=ACCEPTED` in the **InvitationCalendar** copy (through the edit of 05).
- [x] `HubController`: Decline on an **Invitation** event removes it from the **InvitationCalendar**.
- [x] `HubController`: on a **UnifiedEvent** merged from the organizer's **CalendarSource** and an **InvitationCalendar**, Accept goes to the **InvitationCalendar** source.
- [x] `HubController` + `ui_calendar/inspector.rs`: an **Invitation** event without an `ATTENDEE` matching the IMAP login shows «Diese Einladung nennt dich nicht als Teilnehmer» and no answer buttons.

## Comments

- 2026-12-12: Done on `ticket/account-calendars-08`.

  **Which event is an Invitation event, and whose answer.** The calendar fetch now keeps the people of every stored event: `ORGANIZER` and every `ATTENDEE` address (without `mailto:`; an `ATTENDEE` inside a `VALARM` is skipped) from the CalDAV/ICS parse, and `organizer.email` / `attendees[].email` from Google `events.list`. They ride `SourceEventRecord` → merge (organizer of the first copy that names one, attendee addresses of every copy, each once) → `UnifiedEvent.organizer_address` / `attendee_addresses` → two new store columns (`organizer_address`, `attendee_addresses_json`, migrated). `HubController::invitation_copy(event)` (`controller/invitation_answer.rs`) reads an event as an **Invitation** event when one of its `source_ids` is the `invitation_calendar_id` of a switched-on IMAP **MailSource** and its organizer is not that mailbox's login. The owner address is the **MailSource** username (the IMAP login), never the CalDAV or Google login of the **InvitationCalendar** (the tests use the CalDAV login `joe`). Why not the `rsvp_status` the fetch already had: it is read against the CalDAV username (05), and it is `None` for every own event without attendees too, so «nennt dich nicht» would have shown on a dentist appointment. An own event in the **InvitationCalendar** (no organizer, or the owner organizes it) keeps the plain RSVP segments.

  **Answer path.** `rsvp_selected_event` hands an **Invitation** event to `answer_invitation`. Accept and Maybe go through `rsvp_on_source` with the owner address, so the CalDAV GET-then-PUT of 05 changes only the owner's `ATTENDEE`; the local `rsvp_status` changes only when the write succeeded. Decline goes through the new `xbabel_calendar::sync::decline_on_source`: CalDAV `caldav::decline_caldav_event` (GET for the ETag, DELETE with `If-Match` on it, none sent without an ETag; the stored event's own ETag is not used because a merged event carries the ETag of the copy met first), Google `google::decline_google_event` (`events.delete`). After a successful Decline the event leaves the store (new `HubStore::delete_unified_event`) or, when merged, keeps only its other **CalendarSource**s. A failed write shows as a sync error of the **InvitationCalendar** and changes nothing. Both delete helpers are separate from the **Invitation** cancel path of 07.

  **Merged event.** The merge keeps the href of the copy it met first. The **InvitationCalendar** copy's href is the stored one only when the **InvitationCalendar** is the first source of the event; otherwise a CalDAV copy is addressed where the **Invitation** write put it (`invitation_object_url(calendar_url, uid)`).

  **Not named.** `EventInspector.invitation_note` is «Diese Einladung nennt dich nicht als Teilnehmer» / "This invitation does not name you as an attendee" (`interface_language/copy_invitations.rs`) when no attendee address is the IMAP login, and `rsvp` is then empty. `ui_calendar/inspector.rs` draws it through `inspector_answer`, in place of the segmented control.

  **Tests.**
  - calendar `ics_and_rrule`: `a_parsed_event_carries_its_organizer_address_without_mailto`, `a_parsed_event_lists_its_attendee_addresses_but_not_an_email_alarm_recipient`
  - calendar lib `tests`: `a_merged_event_lists_the_attendee_addresses_of_every_copy_once`
  - calendar `sync_engine`: `a_fetched_event_keeps_its_attendee_addresses_through_the_sync`, `a_fetched_event_keeps_its_organizer_address_through_the_sync`
  - calendar `google_provider`: `a_google_event_carries_its_organizer_and_attendee_addresses`
  - calendar `caldav_provider`: `a_declined_event_is_deleted_with_if_match_on_the_etag_of_the_stored_event`
  - store `sqlite_store`: `a_stored_event_keeps_its_organizer_and_attendee_addresses`
  - app `controller::tests::invitation_answer`: `accepting_an_invitation_sets_the_owners_partstat_in_the_invitation_calendar` (checkbox 1), `declining_an_invitation_deletes_it_from_the_invitation_calendar`, `a_declined_invitation_leaves_the_hubs_calendar`, `declining_an_invitation_in_a_google_invitation_calendar_deletes_the_event` (checkbox 2), `accepting_a_merged_invitation_answers_in_the_invitation_calendar_copy`, `declining_a_merged_invitation_keeps_the_event_in_the_org_calendar_only` (checkbox 3), `an_invitation_that_does_not_name_the_owner_says_so_in_the_inspector`, `an_invitation_that_does_not_name_the_owner_offers_no_answer`, `an_english_hub_says_the_invitation_does_not_name_you`, `an_event_the_owner_organizes_in_the_invitation_calendar_is_no_invitation` (checkbox 4)
  - app `controller::tests::calendar_shell`: `inspector_shell_draws_the_invitation_note_in_place_of_the_answer` (checkbox 4, shell)

  Written ahead of their test and then seen RED by switching them off: the English sentence, and the organizer-is-the-owner check.

  **Open.**
  - A Google **InvitationCalendar**: Accept and Maybe still go through the old `rsvp_google_event`, which PATCHes `attendees` with one entry (the Google login, not the IMAP login), and Google replaces the whole list. It needs a GET-and-edit like 05 did for CalDAV. Decline on Google works. On a merged event whose Google **InvitationCalendar** copy is not the first source, the Google event id is unknown (no href), so the answer fails visibly.
  - The answer still runs on the click (as 05 did), not in the background (`CODING_STANDARDS.md`, «No waiting on the UI side»).
  - The local `source_accounts` of a merged event keep the **InvitationCalendar**'s **Account** after Decline until the next calendar sync.
  - The active segment of an **Invitation** event is still `rsvp_status`, read against the CalDAV/Google login.
  - For 09: hook the REPLY mail into `HubController::answer_invitation` (`controller/invitation_answer.rs`) after a successful write. `InvitationCopy.owner_address` is the IMAP login (sender address / `ATTENDEE`), `UnifiedEvent.organizer_address` the recipient. A Decline deletes the copy, so 09 must build the REPLY before `decline_on_source`, or GET the stored object first.

