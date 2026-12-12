# 07: Invitation updates and cancels

**What to build:** A later **Invitation** for an event already in the **InvitationCalendar** (same UID) updates it, and a `METHOD:CANCEL` removes it. A new date or time sets the owner's answer back to «offen»; a text-only change keeps it. See [design answer in 03](03-mail-invitations-into-an-assigned-calendar.md#answer).

**Blocked by:** 06

**Touches:** `crates/xbabel-app/src/controller/hub_sync.rs`, `crates/xbabel-calendar/src/ics.rs`

**Status:** ready-for-agent

- [ ] `HubController`: a `REQUEST` with the same UID and a higher `SEQUENCE` and a new start time updates the stored event and sets the owner's `PARTSTAT` to `NEEDS-ACTION`.
- [ ] `HubController`: a `REQUEST` with the same UID that changes only the summary or description keeps the owner's `PARTSTAT`.
- [ ] `HubController`: a `REQUEST` with a `SEQUENCE` lower than the stored one changes nothing.
- [ ] `HubController`: a `CANCEL` with that UID removes the event from the **InvitationCalendar**.
