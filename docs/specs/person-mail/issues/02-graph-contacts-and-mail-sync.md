# 02: Graph contacts & mail sync (Work)

**What to build:** A Teams/Graph **Account** gains an **AddressBookSource** and a **MailSource**. Enabling them syncs contacts and mail metadata into the person/mail cache read-only, so Work identity and history show up for matching **Person**s.

**Blocked by:** 01 — Person domain, cache & email merge

**Status:** ready-for-agent

- [ ] Graph contacts sync into the cache and contribute emails to **Person** merge.
- [ ] Graph mail syncs metadata/snippets for the default window into the cache and links via From/To/Cc.
- [ ] Sources dock on the existing **Account** (extra consent/scopes); no separate mail-account kind.
- [ ] Sync is read-only; failures leave prior cache rows in place and surface an error.
- [ ] Provider tests use HTTP doubles only; secrets stay in the keyring or in-memory double, never plain files.
