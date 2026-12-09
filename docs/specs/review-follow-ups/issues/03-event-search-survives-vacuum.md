# 03: The event search survives a VACUUM

**What to build:** The search rows in `events_fts` key to the implicit rowid of `unified_events` (ticket 07 of `network-off-the-ui-callbacks`). `unified_events` has a text key, so `VACUUM` may renumber its rowids. Key the search rows to a rowid that `VACUUM` keeps, such as an `INTEGER PRIMARY KEY` on the event side, and migrate an existing store once inside the existing migration step.

**Blocked by:** none

**Touches:** `crates/xbabel-store/src/sqlite.rs`, `crates/xbabel-store/tests/`

**Status:** done

- [x] **xbabel-store**: after inserting events, deleting some so rowids have gaps, running `VACUUM` and reopening, a search by title finds exactly the matching **UnifiedEvent**s.
- [x] **xbabel-store**: a store in the layout of ticket 07 migrates on open and keeps finding its events by title.
- [x] The existing event search tests stay green.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- `VACUUM` with the bundled SQLite keeps the rowids of `unified_events` (its transfer copy carries them), so `a_search_after_vacuum_finds_exactly_the_matching_events` was green on the ticket-07 layout too. It stays as a guard. SQLite only promises that `VACUUM` *may* renumber; a row-by-row reload does renumber, so the RED came from `a_search_after_a_dump_and_reload_finds_exactly_the_matching_events` (helper `dump_and_reload`, like `sqlite3 .dump | sqlite3`).
- `unified_events` now has `search_key INTEGER PRIMARY KEY` and `id TEXT NOT NULL UNIQUE`; the search row's rowid is the `search_key`. Table and migration live in `crates/xbabel-store/src/sqlite_event_search.rs`.
- Migration (`key_event_search_to_search_key`, in `init_schema` after the column migrations): a store without `search_key` is rebuilt once in one transaction. Each event keeps its old rowid as `search_key`, `events_fts` is rebuilt from the titles. It covers the ticket-07 layout and the older `event_id` layout. Test: `a_store_with_search_keyed_to_the_implicit_rowid_still_finds_its_events_after_a_dump_and_reload` (RED with the migration switched off).
