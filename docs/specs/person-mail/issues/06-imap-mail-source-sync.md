# 06: IMAP MailSource sync

**What to build:** An **Account** (or Settings row) can attach a generic IMAP **MailSource**. Sync pulls metadata/snippets for the default window into the same person/mail cache so Joe can exercise person history against a real mailbox without Graph or Gmail.

**Blocked by:** 01 — Person domain, cache & email merge

**Status:** done

- [x] IMAP credentials live in the OS keyring (or in-memory test double), never in `config.toml` or plain files.
- [x] Enabling the **MailSource** syncs From/To/Cc, subject, date, and snippet for the default 24-month window into the cache.
- [x] Synced **MailMessage**s link to **Person**s by the same From/To/Cc rules as Graph/Gmail.
- [x] Sync is read-only; body fetch on open can reuse the ticket-05 path once the sheet exists (metadata sync alone is enough for this ticket’s acceptance).
- [x] Tests use a local/fake IMAP double or loopback fixture — no production mailbox credentials in the suite.
- [x] Live TLS IMAP client (`LiveImapMailbox`) is wired when no fake mailbox is injected; Settings onboarding can add an IMAP **MailSource** (host/user/password → keyring).
