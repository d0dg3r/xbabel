# 04: Unique Account ids and other source ids

**What to build:** Apply the rule of [01](01-unique-calendar-source-ids.md) to **Account** ids and to the ids of every other source kind. `crates/xbabel-app/src/controller/settings.rs` still builds them from `len() + 1`: **Account**s (`teams:<org|personal>:<n>`, `caldav-<n>`, `google-<n>`, `ics-<n>`), **MailSource**s (`src-imap-<n>`), **AddressBookSource**s (`src-carddav-<n>`), Matrix, Slack, Talk, plugin **Account**s and SIP endpoints. After a removal, the next add can repeat an id in use. Two **Account**s with one id would share their secrets in the keyring. See [spec](../spec.md).

**Blocked by:** None (shares `settings.rs` with 02).

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-store/src/config.rs`

**Status:** done

- [x] `HubController`: with a config holding the **Account** `teams:org:3` and one other **Account**, adding a Teams Org **Account** creates an **Account** whose id differs from both.
- [x] `HubController`: the same holds for the CalDAV, Google and ICS **Account** adds.
- [x] `HubController`: adding a **MailSource**, an **AddressBookSource**, a Matrix, Slack, Talk or plugin **Account** or a SIP endpoint after a removal gives an id nobody holds.

## Comments

- 2026-12-12: Cut from 01. The owner's **Account**s `teams:personal:4` and `teams:org:4` share the number 4; only the `personal`/`org` part keeps them apart. No duplicate **Account** id has been seen yet, so a load repair is not asked for here.
- 2026-12-12: Done. `xbabel_store::unused_id_number(config, start, account_prefix)` hands out the first number from `start` (the old `len() + 1`) whose **Account** id no **Account** holds; it shares its loop with `unused_calendar_source_id`. The source an add creates beside its **Account** (`src-imap-<n>`, `sip-ep-<n>`, …) takes the same number, so the check runs on **Account** ids only. Every add in `settings.rs` uses it: Teams (Org and Personal), CalDAV, Google, ICS, IMAP, CardDAV, Matrix, Slack, Talk, plugin, SIP. Tests, each RED with the repeated id first: `controller::settings_accounts::tests::account_ids::*` (Teams Org, CalDAV, Google, ICS against a config holding the id `len() + 1` would give) and `controller::settings_accounts::tests::source_kind_ids::*` (mail, address book, Matrix, Slack, Talk, plugin, SIP: add twice, remove the first, add again). No load repair, as the cut comment says.
