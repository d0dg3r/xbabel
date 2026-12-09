# 07: The event search index is updated without a full scan

**What to build:** Ticket 06 measured what is left of the calendar write: every **UnifiedEvent** runs `DELETE FROM events_fts WHERE event_id = ?1` (`crates/xbabel-store/src/sqlite.rs`). `events_fts` is an FTS5 table whose `event_id` column is `UNINDEXED`, so each delete scans the whole search table: 12–18 ms for 400 rows in one transaction, 3–4 ms without it. The search row of an event is found without a scan, for example by keying the FTS row to the `unified_events` rowid. Every place that deletes or replaces an event's search row uses the same way. An existing store keeps a working search after the update: its search rows are rebuilt once, inside the store's existing migration step.

**Blocked by:** 06

**Touches:** `crates/xbabel-store/src/sqlite.rs`, `crates/xbabel-store/tests/`

**Status:** ready-for-agent

- [ ] **xbabel-store**: an event upserted twice with a new title is found by its new title and no longer by its old one.
- [ ] **xbabel-store**: a deleted event is no longer found by search.
- [ ] **xbabel-store**: a store created with the old search table and reopened finds its existing events by title, and an upsert after the reopen leaves one search row per event.
- [ ] A scratch measurement (400 events, one batch, file-backed store, before and after) is quoted under `## Comments`.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
