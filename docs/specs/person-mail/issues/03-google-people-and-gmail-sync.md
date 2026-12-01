# 03: Google People & Gmail sync (Personal)

**What to build:** A Google **Account** gains People as an **AddressBookSource** and Gmail as a **MailSource**. Sync fills the same person/mail cache so Personal history can share a **Person** with Work when emails match.

**Blocked by:** 01 — Person domain, cache & email merge

**Status:** done

- [x] Google People sync contributes emails to **Person** merge.
- [x] Gmail syncs metadata/snippets for the default window and links via From/To/Cc.
- [x] Sources dock on the existing Google **Account**; Work and Personal **MailMessage**s can share one **Person** with **Context** badges.
- [x] Sync is read-only; failures preserve cache and surface an error.
- [x] Provider tests use HTTP doubles / recorded OAuth seams; no browser launch required for the suite; no tokens on plain disk.
