# 04: Unique Account ids and other source ids

**What to build:** Apply the rule of [01](01-unique-calendar-source-ids.md) to **Account** ids and to the ids of every other source kind. `crates/xbabel-app/src/controller/settings.rs` still builds them from `len() + 1`: **Account**s (`teams:<org|personal>:<n>`, `caldav-<n>`, `google-<n>`, `ics-<n>`), **MailSource**s (`src-imap-<n>`), **AddressBookSource**s (`src-carddav-<n>`), Matrix, Slack, Talk, plugin **Account**s and SIP endpoints. After a removal, the next add can repeat an id in use. Two **Account**s with one id would share their secrets in the keyring. See [spec](../spec.md).

**Blocked by:** None (shares `settings.rs` with 02).

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-store/src/config.rs`

**Status:** ready-for-agent

- [ ] `HubController`: with a config holding the **Account** `teams:org:3` and one other **Account**, adding a Teams Org **Account** creates an **Account** whose id differs from both.
- [ ] `HubController`: the same holds for the CalDAV, Google and ICS **Account** adds.
- [ ] `HubController`: adding a **MailSource**, an **AddressBookSource**, a Matrix, Slack, Talk or plugin **Account** or a SIP endpoint after a removal gives an id nobody holds.

## Comments

- 2026-12-12: Cut from 01. The owner's **Account**s `teams:personal:4` and `teams:org:4` share the number 4; only the `personal`/`org` part keeps them apart. No duplicate **Account** id has been seen yet, so a load repair is not asked for here.
