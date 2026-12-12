# 09: Invitation reply by SMTP

**What to build:** Accept, Maybe and Decline on an **Invitation** also send an iTIP `METHOD:REPLY` mail from the IMAP **Account**'s address to the organizer, over SMTP. Host from the IMAP host, port 587 with STARTTLS, IMAP login and keyring password; the host can be overridden on the mail **Account** card. See [design answer in 03](03-mail-invitations-into-an-assigned-calendar.md#answer).

**Blocked by:** 08

**Touches:** `crates/xbabel-mail/`, `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/calendar.rs`, `crates/xbabel-app/src/ui_settings*.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] `xbabel-calendar`: an iTIP `REPLY` for an **Invitation** carries `METHOD:REPLY`, the same `UID` and `SEQUENCE`, the `ORGANIZER`, and only the owner's `ATTENDEE` with the chosen `PARTSTAT`.
- [ ] `xbabel-mail`: a reply mail is `multipart/alternative` with a short text part and a `text/calendar; method=REPLY` part, `From` the **Account** address, `To` the organizer.
- [ ] `xbabel-mail` SMTP: the mail is sent through a test SMTP server with STARTTLS and the IMAP login; a refused login comes back as an error, not a panic.
- [ ] `HubController`: Accept on an **Invitation** event sends exactly one reply; a failed send leaves the calendar answer in place and shows the error on the event.
- [ ] `HubController` + `ui_settings*.rs` + `main.rs`: the IMAP mail **Account** card shows the SMTP host (preset from the IMAP host) and saves an override.
