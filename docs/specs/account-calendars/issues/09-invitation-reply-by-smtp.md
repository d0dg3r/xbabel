# 09: Invitation reply by SMTP

**What to build:** Accept, Maybe and Decline on an **Invitation** also send an iTIP `METHOD:REPLY` mail from the IMAP **Account**'s address to the organizer, over SMTP. Host from the IMAP host, port 587 with STARTTLS, IMAP login and keyring password; the host can be overridden on the mail **Account** card. See [design answer in 03](03-mail-invitations-into-an-assigned-calendar.md#answer).

**Blocked by:** 08

**Touches:** `crates/xbabel-mail/`, `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/calendar.rs`, `crates/xbabel-app/src/ui_settings*.rs`, `crates/xbabel-app/src/main.rs`

**Status:** done

- [x] `xbabel-calendar`: an iTIP `REPLY` for an **Invitation** carries `METHOD:REPLY`, the same `UID` and `SEQUENCE`, the `ORGANIZER`, and only the owner's `ATTENDEE` with the chosen `PARTSTAT`.
- [x] `xbabel-mail`: a reply mail is `multipart/alternative` with a short text part and a `text/calendar; method=REPLY` part, `From` the **Account** address, `To` the organizer.
- [x] `xbabel-mail` SMTP: the mail is sent through a test SMTP server with STARTTLS and the IMAP login; a refused login comes back as an error, not a panic.
- [x] `HubController`: Accept on an **Invitation** event sends exactly one reply; a failed send leaves the calendar answer in place and shows the error on the event.
- [x] `HubController` + `ui_settings*.rs` + `main.rs`: the IMAP mail **Account** card shows the SMTP host (preset from the IMAP host) and saves an override.

## Comments

- 2026-12-12: Done on `ticket/account-calendars-09`.

  **SMTP crate.** `lettre` 0.11 with `default-features = false` and `smtp-transport`, `builder`, `native-tls`: the blocking transport (xbabel-mail is blocking throughout) on `native-tls`, the TLS stack the IMAP client already uses, so no second TLS stack enters the build. New crates in `Cargo.lock`: `lettre`, `email-encoding`, `email_address`, `httpdate`, `quoted_printable` (`nom` 8, `socket2`, `idna`, `mime`, `fastrand`, `base64` 0.23 were already there). A hand-written client was not simpler once STARTTLS, multi-line replies, AUTH PLAIN/LOGIN, dot-stuffing and RFC 2047 subjects are counted. `rcgen` 0.14 is a dev-dependency of xbabel-mail only (self-signed `localhost` certificate for the scripted server); its lock entries include optional `x509-parser` crates that are not compiled.

  **Where it lives.**
  - `xbabel_calendar::invitation_reply::invitation_reply(&Invitation, owner, status, answered_at) -> Option<String>` builds the REPLY fresh (not by editing the stored text): `METHOD:REPLY`, `UID`, `SEQUENCE`, `DTSTAMP`, `DTSTART`/`DTEND` (UTC, or `VALUE=DATE` for an all-day event), `SUMMARY`, `ORGANIZER` with `CN`, and only the owner's `ATTENDEE` with `CN` and the new `PARTSTAT`. Its own small escape and fold helpers: `ics.rs` was off limits while 11 runs there (merge them into `ics` later).
  - `xbabel_mail::reply_mail`: `ReplyMail { from, to, subject, text, calendar }`, `MimeStamp { date, boundary, message_id }`, `reply_mime` (`multipart/alternative`, `text/plain` then `text/calendar; method=REPLY; charset=utf-8`).
  - `xbabel_mail::smtp_reply::send_reply_mail(server, login, mail, stamp, trusted_roots_pem)`: `Tls::Required` (STARTTLS or nothing; no plain login), IMAP login as `Credentials`, 30 s timeout; every failure is an `Err("SMTP send failed: …")`.
  - `xbabel_mail::reply_sender`: `InvitationReply { invitation, owner_address, status, subject, text }`, trait `InvitationReplySender`, `LiveSmtpSender` (stamps the time, builds REPLY and mail, `From` the owner, `To` the `ORGANIZER`, Message-ID on the owner's domain) and `FakeReplySender` (records; `refusing(message)` fails every send). `SUBMISSION_PORT = 587`.
  - The time is read in `LiveSmtpSender`, not in the Hub controller (wall-clock guardrail).

  **Hub.** `HubController.invitation_reply_sender` (live in the app, the recording fake under `cfg(test)`, so no Hub test reaches the network). The stored text comes from the answer write itself, no extra request: `caldav::answer_caldav_event` (what `rsvp_caldav_event` did, now also returning the stored text; `rsvp_caldav_event` delegates), `decline_caldav_event` now returns the text it removed, `sync::answer_invitation_on_source` and `decline_on_source` hand it back as `Option<String>` (`None` for Google). After a successful write `answer_invitation` parses it (`parse_stored_invitation`) and sends one reply: server = `MailSourceConfig.smtp_host` or the IMAP host, port 587; login = IMAP login + keyring password (`load_imap_password`, key `imap_secret_key`). Subject and text: «Zugesagt/Vielleicht/Abgesagt: <Titel>» / "Accepted/Tentative/Declined: <title>". A failed send leaves the calendar answer as written and is kept per event id: `EventInspector.reply_error` «Antwort an den Organisator nicht gesendet: …» / "Reply to the organizer not sent: …", drawn under the answer in `ui_calendar/inspector.rs`. When a Decline left no event to show it on, the same sentence goes to the IMAP **MailSource** row (`last_mail_sync_errors`). A failed calendar write sends nothing (by construction, no own test).

  **Settings.** `MailSourceConfig.smtp_host: Option<String>` (serde default). `SettingsInvitationCalendarCard` gains `smtp_host_label` («Antworten auf Einladungen senden über» / "Send invitation replies through") and `smtp_host` (the saved host, else the IMAP host); `set_mail_smtp_host(mail_source_id, typed)` saves it trimmed, blank clears it. Shell: `ui_settings::SmtpHostField` (one input bound to the IMAP **MailSource** of the shown **Account**, filled before a frame from `frame_probe.rs`, saved on Enter or blur). `main.rs` holds the field (+3 lines) and the **Account** label field's creation moved into `ui_settings/accounts.rs` (`account_label_field`), so `main.rs` shrank 1988 → 1981 (ceiling list updated).

  **Tests.**
  - calendar `invitation_reply`: `a_reply_carries_the_identity_the_organizer_and_only_the_owner_with_the_answer`, `a_reply_to_an_all_day_invitation_keeps_its_dates` (checkbox 1)
  - mail `reply_mail`: `a_reply_mail_is_multipart_alternative_with_text_and_the_calendar_reply` (checkbox 2)
  - mail `smtp_reply` (scripted SMTP server, real STARTTLS handshake with an `rcgen` certificate through a `native-tls` acceptor, the client told to trust it): `the_reply_goes_through_starttls_and_logs_in_with_the_imap_login`, `a_refused_login_comes_back_as_an_error`, `a_server_without_starttls_gets_no_login`, `the_live_sender_mails_the_invitation_reply_from_the_owner_to_the_organizer` (checkbox 3)
  - core `mail_source_invitations`: `a_mail_source_saved_without_an_smtp_host_loads_as_none`
  - app `controller::tests::invitation_reply`: `accepting_an_invitation_sends_one_reply_from_the_imap_login_to_the_organizer`, `a_failed_reply_shows_its_error_on_the_event`, `a_failed_reply_keeps_the_answer_in_the_calendar`, `an_english_hub_says_the_reply_to_the_organizer_was_not_sent`, `declining_an_invitation_replies_declined_for_the_deleted_copy`, `a_failed_reply_to_a_declined_invitation_shows_on_the_mail_source_row`, `the_reply_goes_through_the_smtp_host_saved_on_the_card` (checkbox 4)
  - app `controller::tests::calendar_shell`: `inspector_shell_draws_the_failed_reply_under_the_answer`
  - app `controller::tests::invitation_settings`: `the_card_shows_the_imap_host_as_the_smtp_host`, `an_smtp_host_typed_on_the_card_is_saved_as_the_override`, `clearing_the_smtp_host_on_the_card_shows_the_imap_host_again`, `an_english_hub_labels_the_smtp_host_send_invitation_replies_through` (checkbox 5)
  - app `controller::tests::invitation_shell`: `the_mail_account_card_draws_the_smtp_host_the_hub_hands_it`, `the_smtp_host_typed_on_the_card_is_saved_through_the_hub`, `the_hub_window_holds_the_smtp_host_field_and_fills_it_before_a_frame` (checkbox 5, shell)

  Green on the first run (guards), then seen RED by switching the behaviour off: `a_server_without_starttls_gets_no_login` (`Tls::Opportunistic`), `the_live_sender_mails_the_invitation_reply_from_the_owner_to_the_organizer` (`To` the owner), `a_failed_reply_keeps_the_answer_in_the_calendar` (answer reset on failure), `an_english_hub_says_the_reply_to_the_organizer_was_not_sent` (German sentence). `a_refused_login_comes_back_as_an_error` was green at once and not switched off (the error path is `lettre`'s; the test holds that a 535 is an `Err` carrying the server's words, no panic).

  **Seam note.** The Hub tests of checkbox 4 run against the recording `FakeReplySender` at the `InvitationReplySender` seam (as 06's **Hub** tests use `FakeImapMailbox`); the live sender behind that seam is tested against the scripted SMTP server.

  **Open.**
  - A Google **InvitationCalendar** keeps no iCalendar text, so no reply is sent for it (and Accept/Maybe there is still the broken PATCH, see [12](12-google-invitation-answer-keeps-attendees.md)). 12 should build the reply from the Google event (`iCalUID`, `sequence`, organizer, times).
  - The reply runs on the click with the calendar write, including the keyring read of the IMAP password and the SMTP dialogue (up to 30 s on a dead server), against CODING_STANDARDS «No waiting on the UI side». It belongs to [13](13-answers-in-the-background.md).
  - The reply error lives in memory per event id until the next successful reply for that event (not persisted, not cleared by a sync).
  - No `RECURRENCE-ID`: an answer always replies for the whole series.
  - The SMTP host field shows the first IMAP **MailSource** of the shown **Account**; a second one on the same **Account** shows its host as text only.

