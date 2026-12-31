# 30: No reminder for a deleted event

**What to build:** A reminder that already shows goes away when its event is deleted, or follows it when it is moved. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/stage.rs`

**Status:** done

**Upstream:** `e7323a99`, `69b44340`

- [x] **Hub**: after a sync without the event, its reminder is gone. Today it stays until a minute after the start.
- [x] **Hub**: a moved event is reminded at its new time.
- [x] **Hub**: a source that fails to load once removes no reminder and brings no dismissed one back.

## Comments

- 2026-12-31: a dismissal now belongs to the event at its time, under its id and its iCalUID. A merged event changes its id when one of its sources fails; a dismissed reminder would have come back then.
- An event that is declined loses its reminder too.
