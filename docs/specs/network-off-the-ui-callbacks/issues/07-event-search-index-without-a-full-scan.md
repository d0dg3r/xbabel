# 07: The event search index is updated without a full scan

**What to build:** Ticket 06 measured what is left of the calendar write: every **UnifiedEvent** runs `DELETE FROM events_fts WHERE event_id = ?1` (`crates/xbabel-store/src/sqlite.rs`). `events_fts` is an FTS5 table whose `event_id` column is `UNINDEXED`, so each delete scans the whole search table: 12–18 ms for 400 rows in one transaction, 3–4 ms without it. The search row of an event is found without a scan, for example by keying the FTS row to the `unified_events` rowid. Every place that deletes or replaces an event's search row uses the same way. An existing store keeps a working search after the update: its search rows are rebuilt once, inside the store's existing migration step.

**Blocked by:** 06

**Touches:** `crates/xbabel-store/src/sqlite.rs`, `crates/xbabel-store/tests/`

**Status:** done

- [x] **xbabel-store**: an event upserted twice with a new title is found by its new title and no longer by its old one.
- [x] **xbabel-store**: a deleted event is no longer found by search.
- [x] **xbabel-store**: a store created with the old search table and reopened finds its existing events by title, and an upsert after the reopen leaves one search row per event.
- [x] A scratch measurement (400 events, one batch, file-backed store, before and after) is quoted under `## Comments`.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

2026-12-09, scratch measurement (not committed): debug build, 400 **UnifiedEvent**s written five times through one `upsert_unified_events` call each into one file-backed `SqliteHubStore` (tmpfs, scratchpad). Two runs each.

- Before (`DELETE FROM events_fts WHERE event_id = ?1`): first write 14.4–19.5 ms, rewrites 20.1–21.0 ms.
- After (search row keyed to the `unified_events` rowid): first write 6.4 ms, rewrites 6.6–7.0 ms.

How: `events_fts` is now `fts5(title)` and its rowid is the event's `unified_events` rowid (an upsert keeps that rowid). The upsert reads the rowid through the primary key, then deletes and inserts the search row by rowid; `delete_event_on` removes the search row before the event row, so a later event that reuses the rowid starts clean. Search joins on `rowid`. A store whose `events_fts` still has the `event_id` column rebuilds it once in `init_schema` (`key_event_search_by_rowid`: drop, recreate, refill from `unified_events`, one transaction).

Tests (`crates/xbabel-store/tests/event_search_index.rs`): `an_event_upserted_twice_is_found_by_its_new_title_only`, `an_event_whose_last_calendar_source_is_forgotten_is_no_longer_found`, `an_event_whose_only_account_is_forgotten_is_no_longer_found`, `a_store_with_the_old_search_table_finds_its_events_after_reopen` (red after the rowid switch, green with the migration), `an_upsert_after_reopening_an_old_store_leaves_one_search_hit_per_event`. The first three already held on the old layout; they pin the behaviour across the switch. Note: implicit rowids can change under `VACUUM`; the store never runs one.
