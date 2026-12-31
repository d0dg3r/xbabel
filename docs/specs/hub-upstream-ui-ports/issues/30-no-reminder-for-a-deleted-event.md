# 30: No reminder for a deleted event

**What to build:** A reminder that already shows goes away when its event is deleted, or follows it when it is moved. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/stage.rs`

**Status:** ready-for-agent

**Upstream:** `e7323a99`, `69b44340`

- [ ] **Hub**: after a sync without the event, its reminder is gone. Today it stays until a minute after the start.
- [ ] **Hub**: a moved event is reminded at its new time.
- [ ] **Hub**: a source that fails to load once removes no reminder and brings no dismissed one back.
