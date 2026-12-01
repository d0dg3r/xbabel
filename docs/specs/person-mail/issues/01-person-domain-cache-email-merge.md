# 01: Person domain, cache & email merge

**What to build:** The Hub can form a **Person** from address-book data and known emails, merge only on normalized email, and attach **MailMessage**s when From, To, or Cc match — all against fakes, so merge and linking are demoable offline.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Two fake **AddressBookSource** entries that share an email become one **Person**; display-name-only pairs stay separate.
- [ ] A fake **MailMessage** links to that **Person** when From, To, or Cc contains one of its emails; Bcc does not link.
- [ ] The Hub **Context** filter hides **MailMessage**s outside the selected **Context**.
- [ ] Metadata/snippet outside the default 24-month window are not in the default person history set.
- [ ] Tests use fakes only: no browser, no live Graph/Gmail/IMAP, no tokens on plain disk.
