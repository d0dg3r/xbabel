# 14: A sync removes events its CalendarSource no longer holds

**What to build:** After a **CalendarSource** was fetched without error, every stored **UnifiedEvent** of that source inside the fetched window that the fetch did not return loses that source, and is removed when no source is left. Today a sync only upserts (`apply_fetched_sync` in `crates/xbabel-app/src/controller/settings.rs`, `sync_calendar_sources` in `crates/xbabel-calendar/src/sync.rs`), so an event deleted on the server, cancelled by [07](07-invitation-updates-and-cancels.md) or moved stays in the **Hub** forever. [11](11-calendar-fetch-reads-zoned-times.md) makes this visible: occurrences of zoned series get new ids (`uid#<start epoch>`), so the old occurrences at the wrong hour would stay beside the new ones. See [spec](../spec.md).

**Blocked by:** None (11 is merged; ship together with it).

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-calendar/src/sync.rs`, `crates/xbabel-store/src/sqlite.rs`, `crates/xbabel-store/src/lib.rs`

**Status:** ready-for-agent

- [ ] `HubController`: a stored event of source A inside the sync window that the next successful fetch of A does not return is gone from the **Hub**'s events.
- [ ] `HubController`: a merged **UnifiedEvent** of sources A and B that the fetch of A no longer returns keeps B (and B's **Account**) and stays.
- [ ] `HubController`: a source whose fetch failed keeps all its stored events; events outside the sync window are kept.
- [ ] `HubController`: after a fetch that returns a zoned series at its corrected hour, the occurrences stored at the old hour are gone (no duplicates).

## Comments

- 2026-12-12: Found while merging 11 (its open point on stored records). `sync_window(now)` in `crates/xbabel-calendar/src/sync.rs` gives the fetched window; the store already removes a source from events in `forget_calendar_sources` (sqlite.rs), which shows the shape for keeping merged events.
