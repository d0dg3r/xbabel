# 01: The mail sync fetches in the background, beside the calendar

**What to build:** `xbabel-mail` splits the address book and mail sync into a fetch (source configs and a secret store in, entries, messages and errors out) and an ingest into the `PersonMailIndex`. One sync starts the calendar fetch and the mail fetch together on the background executor. The **Hub** applies each result when it lands. The sync state moves from the view into the **HubController** and counts as running until both halves have landed. The ingest drops results of sources no longer configured or enabled. A mail error shows the same notice as today.

**Blocked by:** none

**Touches:** `crates/xbabel-mail/src/sync.rs`, `crates/xbabel-mail/tests/`, `crates/xbabel-app/src/controller/address_book.rs`, `crates/xbabel-app/src/controller/settings_sync.rs`, `crates/xbabel-app/src/ui_settings/mod.rs`, `crates/xbabel-app/src/controller/tests/`

**Status:** ready-for-agent

- [ ] **xbabel-mail**: the fetch against the fake `ImapMailbox` and `CardDavDirectory` returns entries, messages and errors without an index.
- [ ] **xbabel-mail**: the ingest drops the results of a source id that is not in the live set.
- [ ] **Hub**: with the mail fetch held, the calendar result applies and the **Person**s are unchanged until the mail result lands.
- [ ] **Hub**: a second «Jetzt synchronisieren» while either half runs starts nothing.
- [ ] **Hub**: a **MailSource** removed while its fetch runs adds no **Person** and no **MailMessage**.
- [ ] **Hub**: a failed **MailSource** shows the same notice as today; the mail sync clock moves when the mail result is applied.
- [ ] The sync callback in `ui_settings/mod.rs` no longer calls `sync_person_mail_now`.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
