# 06: The calendar sync writes its events in one transaction

**What to build:** Ticket 05's acceptance run found the last gap: applying a finished calendar sync (`apply_calendar_sync` → `apply_fetched_sync`, `controller/settings.rs`) costs 124–132 ms on the UI side, at start and on every sync. It writes every **UnifiedEvent** with its own `upsert_unified_event`, so each row is its own SQLite transaction. The store gets a batch write that upserts all events of one sync in one transaction, and the **Hub** uses it. Confirm the cause before the fix: time the row loop against `refresh_from_store()` on a file-backed store with a few hundred events (a scratch measurement, not a committed timing test). If `refresh_from_store()` dominates, stop and report instead of building.

**Blocked by:** 01, 04

**Touches:** `crates/xbabel-store/src/lib.rs`, `crates/xbabel-store/src/sqlite.rs`, `crates/xbabel-store/tests/`, `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-app/src/controller/tests/`

**Status:** done

- [x] **xbabel-store**: a batch upsert of **UnifiedEvent**s stores every event, and a batch whose write fails part-way leaves none of its events stored.
- [x] **Hub**: applying a calendar sync result stores its events through the batch write; the Calendar shows them as before.
- [x] The scratch measurement (row loop vs `refresh_from_store()`, before and after) is quoted under `## Comments`.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

2026-12-09, scratch measurement (not committed): debug build, 400 **UnifiedEvent**s written three times into one file-backed `SqliteHubStore`, then `list_events_in_range` over everything (what `refresh_from_store()` reads).

- On disk (NVMe, `$HOME`): row loop 636 / 1020 / 1730 ms against `refresh_from_store()` 0.9–1.6 ms. The row loop dominates, so the fix went ahead. With `upsert_unified_events`: 16.5 / 24.1 / 22.5 ms, refresh 0.9–1.3 ms.
- On tmpfs: row loop 21.5–30.4 ms, batch 13.8–20.6 ms, refresh 0.7–0.9 ms. Most of the per-row cost on disk is the commit of each row's own transaction.
- Left for later: each row still runs `DELETE FROM events_fts WHERE event_id = ?1` on an `UNINDEXED` column, a scan of the whole FTS table. A raw-SQL run of the same 400 rows in one transaction took 12–18 ms with that delete and 3–4 ms without it.

Tests: `batch_upsert_stores_every_unified_event`, `batch_upsert_that_fails_part_way_stores_none_of_its_events` (`crates/xbabel-store/tests/unified_event_batch.rs`); `a_calendar_sync_stores_its_events_through_the_batch_write` (`controller/tests/calendar_sync_batch.rs`, a store whose single-row write refuses). Existing `hub_sync` tests show the Calendar listing as before.
