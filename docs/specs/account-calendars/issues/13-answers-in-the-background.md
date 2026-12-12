# 13: Answers run in the background

**What to build:** Accept, Maybe and Decline (plain RSVP and **Invitation** answers) run their network writes in the background, as the Hub's sync does, and the event shows the result when it lands. Today `HubController::rsvp_selected_event` and `answer_invitation` do the GET/PUT/DELETE on the click, against CODING_STANDARDS «No waiting on the UI side». See [08](08-answering-an-invitation.md).

**Blocked by:** 08

**Touches:** `crates/xbabel-app/src/controller/calendar.rs`, `crates/xbabel-app/src/controller/invitation_answer.rs`, `crates/xbabel-app/src/ui_calendar/inspector.rs`

**Status:** done

- [x] `HubController`: choosing Accept returns before any request is sent and marks the event's answer as pending; applying the background result sets the answer, or shows the error and restores the old answer.
- [x] `ui_calendar/inspector.rs`: a pending answer is shown as pending, and the shell hands the answer to the background job the sync uses.

## Comments

- 2026-12-12: Cut from the open points of 08; the click-time write dates from the RSVP path before this spec.
- 2026-12-12: Done on `ticket/account-calendars-13` (from 12's tip).

  **Shape (as the sync: request, run, apply).** New `controller/event_answer.rs`.
  - `HubController::rsvp_selected_event(status) -> Result<Option<EventAnswer>, StoreError>` does no I/O. It builds an `EventAnswer` (event id, status, target **CalendarSource**, UID, href, and either `Rsvp { attendee }` or `Invitation { owner_address, reply: ReplyRoute { mail_source, server, subject } }`) and records the status in `pending_answers`. An event without a writable **CalendarSource** takes the answer locally at once (`None`), as before. `answer_invitation` became `invitation_answer` (builds the request) plus `apply_declined_invitation`.
  - `run_event_answer(answer, &dyn SecretStore, &dyn InvitationReplySender) -> AnsweredEvent` is a free function: the calendar write (`rsvp_on_source`, `answer_invitation_on_source` or `decline_on_source`), then for an **Invitation** the keyring read of the IMAP password and the SMTP reply.
  - `HubController::apply_event_answer(answered)` clears the pending mark. A written answer becomes the event's (`rsvp_status`, or Decline drops the **InvitationCalendar** copy) and keeps the reply outcome as in 09. A failed write adds a sync error of the **CalendarSource** and leaves the store alone, so the old answer shows again.
  - `HubController.invitation_reply_sender` is gone. The sender is a parameter of the run: the shell passes `LiveSmtpSender`, the tests pass `FakeReplySender`.
  - The reply subject is now built on the click from the event title (`invitation_reply_subject(status, title)`), not from the stored `SUMMARY`.

  **Inspector.** `EventInspector.answer_pending`: «Antwort wird gesendet…» / "Sending answer…" while the answer runs. The pending status is the active segment until the result lands. Shell (`ui_calendar/inspector.rs`): the segment click runs `if let Ok(Some(answer)) = this.hub.rsvp_selected_event(status) { this.run_answer_in_background(answer, cx) }`. `run_answer_in_background` runs `run_event_answer` with `OsKeyringSecretStore` and `LiveSmtpSender` on `cx.background_executor()` (the pattern of `trigger_sync`), then calls `apply_event_answer` in `this.update`. `inspector_answer` draws the pending line under the answer, and the failed-reply line beneath it. `main.rs` is untouched.

  **Tests.**
  - app `controller::tests::event_answer`: `choosing_accept_returns_before_any_request_is_sent`, `a_chosen_answer_shows_as_pending_in_the_inspector`, `the_pending_answer_is_the_active_segment`, `a_landed_answer_is_no_longer_pending`, `a_failed_answer_restores_the_old_answer` (checkbox 1, each RED first); `a_landed_answer_sets_the_events_answer`, `a_failed_answer_shows_its_error_on_its_calendar_source`, `an_english_hub_shows_the_answer_as_sending` (green on arrival as guards; each seen RED by switching the behaviour off, then restored)
  - app `controller::tests::calendar_shell`: `inspector_shell_draws_a_pending_answer_under_the_answer`, `inspector_shell_runs_the_chosen_answer_on_the_background_executor` (checkbox 2, source scans like 06/09). `inspector_shell_draws_the_failed_reply_under_the_answer` now scans the `when_some` that draws the reply error.
  - Existing tests from 08, 09, 12 (`invitation_answer`, `invitation_reply`, `google_invitation_answer`, `calendar::rsvp_selected_event_dispatches_patch_to_google_calendar_source`, `settings_accounts_tests::source_ids`) now drive request, run, apply through `tests::event_answer::answer_selected_event(_with)`. Their assertions are unchanged.

  **Behaviour change.** A plain RSVP whose write fails no longer keeps the new answer locally: the old one stays and the error shows (before, the local answer changed anyway).

  **Open.**
  - A second click while an answer is pending starts a second background run; the last one to land wins. Nothing serialises answers per event.
  - The pending mark lives in memory only. A Hub closed mid-answer forgets it; the write may or may not have reached the server, and the next sync shows the server's answer.
  - The result lands only while the view lives (`this.update`). The job is not cancelled when the window closes.
