# 03: The event search survives a VACUUM

**What to build:** The search rows in `events_fts` key to the implicit rowid of `unified_events` (ticket 07 of `network-off-the-ui-callbacks`). `unified_events` has a text key, so `VACUUM` may renumber its rowids. Key the search rows to a rowid that `VACUUM` keeps, such as an `INTEGER PRIMARY KEY` on the event side, and migrate an existing store once inside the existing migration step.

**Blocked by:** none

**Touches:** `crates/xbabel-store/src/sqlite.rs`, `crates/xbabel-store/tests/`

**Status:** ready-for-agent

- [ ] **xbabel-store**: after inserting events, deleting some so rowids have gaps, running `VACUUM` and reopening, a search by title finds exactly the matching **UnifiedEvent**s.
- [ ] **xbabel-store**: a store in the layout of ticket 07 migrates on open and keeps finding its events by title.
- [ ] The existing event search tests stay green.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
