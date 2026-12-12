# 06: New Invitations into the InvitationCalendar

**What to build:** The owner assigns an **InvitationCalendar** to an IMAP **MailSource**, and every new **Invitation** (`METHOD:REQUEST`) in its INBOX for an event that has not ended is written into that **CalendarSource** as a full event with the owner's `PARTSTAT=NEEDS-ACTION`. See [design answer in 03](03-mail-invitations-into-an-assigned-calendar.md#answer).

**Blocked by:** 05

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-mail/src/imap_mail.rs`, `crates/xbabel-calendar/src/ics.rs`, `crates/xbabel-app/src/controller/hub_sync.rs`, `crates/xbabel-app/src/controller/settings_accounts.rs`, `crates/xbabel-app/src/ui_settings*.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] `xbabel-core`: `MailSourceConfig` carries an optional `invitation_calendar_id`; a config without it loads as none.
- [ ] `xbabel-calendar`: an iTIP iCalendar text is parsed into an **Invitation**: `METHOD`, `UID`, `SEQUENCE`, `ORGANIZER`, every `ATTENDEE` with its `PARTSTAT`, summary, description, location, start, end, meeting link.
- [ ] `xbabel-mail`: from a raw MIME message, the iCalendar text of an inline `text/calendar` part or an `.ics` attachment (base64 or quoted-printable) is returned; a message without one returns none.
- [ ] `xbabel-mail` IMAP: the INBOX fetch asks for `BODYSTRUCTURE` and fetches only the iCalendar part of messages that have one.
- [ ] `HubController`: a sync that brings an **Invitation** for a future event writes it into the **InvitationCalendar** with the owner's `PARTSTAT=NEEDS-ACTION`, `ORGANIZER`, every `ATTENDEE`, description, location and meeting link; a **MailSource** without an **InvitationCalendar** writes nothing; an event that has ended is skipped.
- [ ] `HubController`: turning the assignment on searches the last 30 days of the INBOX once; later syncs read only new mail.
- [ ] `HubController` + `ui_settings*.rs` + `main.rs`: the IMAP mail **Account** card shows «Einladungen eintragen in» with the writable CalDAV and Google **CalendarSource**s, preselects the **Context** default without turning it on, and the owner's choice is saved.
