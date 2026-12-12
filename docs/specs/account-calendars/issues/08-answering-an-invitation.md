# 08: Answering an Invitation

**What to build:** In the event inspector, Accept and Maybe on an **Invitation** event change only the owner's own `ATTENDEE` in the **InvitationCalendar**, Decline removes the event there, and an **Invitation** that does not name the owner says so and offers no answer. When the owner is also the organizer in another **CalendarSource** (one merged **UnifiedEvent**), the answer goes to the **InvitationCalendar** copy. See [design answer in 03](03-mail-invitations-into-an-assigned-calendar.md#answer).

**Blocked by:** 06

**Touches:** `crates/xbabel-app/src/controller/calendar.rs`, `crates/xbabel-app/src/controller/catalog_calendar/inspector.rs`, `crates/xbabel-app/src/ui_calendar/inspector.rs`

**Status:** ready-for-agent

- [ ] `HubController`: Accept on an **Invitation** event sets the owner's `PARTSTAT=ACCEPTED` in the **InvitationCalendar** copy (through the edit of 05).
- [ ] `HubController`: Decline on an **Invitation** event removes it from the **InvitationCalendar**.
- [ ] `HubController`: on a **UnifiedEvent** merged from the organizer's **CalendarSource** and an **InvitationCalendar**, Accept goes to the **InvitationCalendar** source.
- [ ] `HubController` + `ui_calendar/inspector.rs`: an **Invitation** event without an `ATTENDEE` matching the IMAP login shows «Diese Einladung nennt dich nicht als Teilnehmer» and no answer buttons.
