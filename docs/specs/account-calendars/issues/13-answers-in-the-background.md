# 13: Answers run in the background

**What to build:** Accept, Maybe and Decline (plain RSVP and **Invitation** answers) run their network writes in the background, as the Hub's sync does, and the event shows the result when it lands. Today `HubController::rsvp_selected_event` and `answer_invitation` do the GET/PUT/DELETE on the click, against CODING_STANDARDS «No waiting on the UI side». See [08](08-answering-an-invitation.md).

**Blocked by:** 08

**Touches:** `crates/xbabel-app/src/controller/calendar.rs`, `crates/xbabel-app/src/controller/invitation_answer.rs`, `crates/xbabel-app/src/ui_calendar/inspector.rs`

**Status:** ready-for-agent

- [ ] `HubController`: choosing Accept returns before any request is sent and marks the event's answer as pending; applying the background result sets the answer, or shows the error and restores the old answer.
- [ ] `ui_calendar/inspector.rs`: a pending answer is shown as pending, and the shell hands the answer to the background job the sync uses.

## Comments

- 2026-12-12: Cut from the open points of 08; the click-time write dates from the RSVP path before this spec.
