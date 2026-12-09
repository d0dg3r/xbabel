# 06: The calendar sync writes its events in one transaction

**What to build:** Ticket 05's acceptance run found the last gap: applying a finished calendar sync (`apply_calendar_sync` → `apply_fetched_sync`, `controller/settings.rs`) costs 124–132 ms on the UI side, at start and on every sync. It writes every **UnifiedEvent** with its own `upsert_unified_event`, so each row is its own SQLite transaction. The store gets a batch write that upserts all events of one sync in one transaction, and the **Hub** uses it. Confirm the cause before the fix: time the row loop against `refresh_from_store()` on a file-backed store with a few hundred events (a scratch measurement, not a committed timing test). If `refresh_from_store()` dominates, stop and report instead of building.

**Blocked by:** 01, 04

**Touches:** `crates/xbabel-store/src/lib.rs`, `crates/xbabel-store/src/sqlite.rs`, `crates/xbabel-store/tests/`, `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-app/src/controller/tests/`

**Status:** ready-for-agent

- [ ] **xbabel-store**: a batch upsert of **UnifiedEvent**s stores every event, and a batch whose write fails part-way leaves none of its events stored.
- [ ] **Hub**: applying a calendar sync result stores its events through the batch write; the Calendar shows them as before.
- [ ] The scratch measurement (row loop vs `refresh_from_store()`, before and after) is quoted under `## Comments`.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
