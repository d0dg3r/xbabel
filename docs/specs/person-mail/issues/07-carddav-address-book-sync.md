# 07: CardDAV AddressBook sync

**What to build:** Settings can add a CardDAV **AddressBookSource** (URL, username, password in keyring). Sync pulls contacts (FN + EMAIL, optional TEL) into the same **PersonMailIndex** merge rules as Graph/Google — CalDAV-style auth, no write-back.

**Blocked by:** 01 — Person domain, cache & email merge

**Status:** done

- [x] CardDAV credentials live only in the OS keyring (or in-memory test double), never in `config.toml`.
- [x] Enabling the **AddressBookSource** syncs contacts into **Person** merge by normalized email; phones attach when present (fake + vCard parse).
- [x] Tests use a fake CardDAV/HTTP double — no live iCloud/Nextcloud credentials in CI.
- [x] Settings onboarding can add CardDAV beside CalDAV/IMAP patterns.
- [x] Live CardDAV `addressbook-query` / REPORT path wires when Hub syncs without a fake directory.
