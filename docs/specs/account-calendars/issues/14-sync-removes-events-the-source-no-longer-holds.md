# 14: A sync removes events its CalendarSource no longer holds

**What to build:** After a **CalendarSource** was fetched without error, every stored **UnifiedEvent** of that source inside the fetched window that the fetch did not return loses that source, and is removed when no source is left. Today a sync only upserts (`apply_fetched_sync` in `crates/xbabel-app/src/controller/settings.rs`, `sync_calendar_sources` in `crates/xbabel-calendar/src/sync.rs`), so an event deleted on the server, cancelled by [07](07-invitation-updates-and-cancels.md) or moved stays in the **Hub** forever. [11](11-calendar-fetch-reads-zoned-times.md) makes this visible: occurrences of zoned series get new ids (`uid#<start epoch>`), so the old occurrences at the wrong hour would stay beside the new ones. See [spec](../spec.md).

**Blocked by:** None (11 is merged; ship together with it).

**Touches:** `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-calendar/src/sync.rs`, `crates/xbabel-store/src/sqlite.rs`, `crates/xbabel-store/src/lib.rs`

**Status:** done

- [x] `HubController`: a stored event of source A inside the sync window that the next successful fetch of A does not return is gone from the **Hub**'s events.
- [x] `HubController`: a merged **UnifiedEvent** of sources A and B that the fetch of A no longer returns keeps B (and B's **Account**) and stays.
- [x] `HubController`: a source whose fetch failed keeps all its stored events; events outside the sync window are kept.
- [x] `HubController`: after a fetch that returns a zoned series at its corrected hour, the occurrences stored at the old hour are gone (no duplicates).

## Comments

- 2026-12-12: Found while merging 11 (its open point on stored records). `sync_window(now)` in `crates/xbabel-calendar/src/sync.rs` gives the fetched window; the store already removes a source from events in `forget_calendar_sources` (sqlite.rs), which shows the shape for keeping merged events.
- 2026-12-12: Done on `ticket/account-calendars-14`.

  **Tests** (`crates/xbabel-app/src/controller/tests/calendar_sync_removals.rs`, all through `apply_calendar_sync` unless named):
  - box 1: `a_stored_event_the_next_fetch_of_its_source_no_longer_returns_is_gone`
  - box 2: `a_merged_event_the_fetch_of_one_source_drops_keeps_the_other_source_and_its_account`
  - box 3: `a_source_whose_fetch_failed_keeps_its_stored_events`, `a_stored_event_outside_the_sync_window_is_kept`, `a_stored_event_that_crosses_the_window_start_is_kept` (locks the edge rule below; green on writing, red when the rule is changed to overlap)
  - box 4: `a_fetch_of_a_zoned_series_at_its_corrected_hour_leaves_no_occurrence_at_the_old_hour` (a real `fetch_all_enabled_sources` of a `TZID` weekly series from a local feed; the old-hour rows carry the pre-11 ids. Green on writing, since box 1 already covers it; without the removal it lists eight starts)
  - Hub-created events: `an_event_created_in_the_hub_whose_write_never_reached_its_source_is_kept`
  - Outlook refetch path: `a_refetch_after_a_token_renewal_removes_events_its_source_no_longer_holds` (`apply_calendar_refetch`)
  - Provider (`crates/xbabel-calendar/tests/sync_engine.rs`): `the_fetch_names_only_the_sources_it_fetched_without_error`, `the_fetch_carries_the_window_it_asked_its_sources_for`, `an_outlook_source_without_a_graph_token_is_not_named_as_fetched`

  **Decisions.**
  - `FetchedCalendar` now says which sources answered: `synced_source_ids` (replaces the `synced_sources` count; `SyncReport.synced_sources` stays a count) and `window` (the `sync_window(now)` every source was asked for).
  - Window edge: only an event wholly inside the window (`start > window start` and `end < window end`, strict) can lose a source. An event that crosses or touches an edge stays, since a source may leave it out of its answer. Never delete what the fetch could not have returned.
  - Which source leaves: each source in `synced_source_ids` leaves every stored event inside the window whose id the fetch did not return. Sources that failed, were switched off, or were not part of the fetch (the Outlook refetch only fetches one **Account**) keep their events. An event with a source left keeps it, and its `source_accounts` are rebuilt from the configured owners. An event with no source left is deleted.
  - Store: `forget_calendar_sources` and the new `HubStore::forget_calendar_sources_of_events` share one private `strip_calendar_sources` in `sqlite.rs`.
  - Code: `controller/calendar_sync_removals.rs` (`forget_events_the_fetch_did_not_return`). Both calendar landings call it before writing the fetched events: `apply_calendar_sync` (every kind: CalDAV, ICS, Google, Outlook go through `fetch_all_enabled_sources`) and `apply_calendar_refetch` (Outlook after a token renewal). `apply_source_fetch` is the mail side (address books and mailboxes) and holds no calendar events. `sync_now` / `sync_calendar_sources` still only upsert: they write through the `EventCache` seam, which cannot delete, and `sync_now` only runs in tests.
  - An Outlook source whose **Account** has no Graph token in the keyring used to count as fetched with zero events. That would have emptied it. It now counts as not asked: no error and nothing dropped.
  - Hub-created events: there is no pending-write queue. `create_event_into` writes to the target sources right away; a failed write is recorded as a sync error and the row is stored anyway, with the target in `source_ids` and no `remote_href`. Such a row (id ends with `@xbabel.local`, the Hub's UID domain, now the `HUB_EVENT_UID_DOMAIN` const, and no `remote_href`) is never removed. A Hub-created row whose write did succeed is removed by the next sync of that source. The source returns its copy under its own id, so the Hub showed that event twice before.

  **Outside the Touches line:** `crates/xbabel-app/src/controller/hub_sync.rs`, `controller/outlook_token_renewal.rs`, `controller/calendar.rs` (UID domain const), `controller/calendar_sync_removals.rs` (new), `docs/agents/code-matrix.md` (row), test literals in `controller/tests/hub_sync.rs` and `calendar_sync_batch.rs`.

  **Open.**
  - Google (`maxResults=250`) and Outlook (`$top=250`) fetch one page and do not follow `nextPageToken` / `@odata.nextLink`. With more than 250 events (series occurrences count) in the 120-day window, an event past the cut that an earlier sync stored is now removed. Before, it stayed. Following the next page is its own ticket.
  - When source A returns a merged event and source B failed, the upsert still writes the event with only A in `source_ids`, because the fetched row replaces the stored one. The event stays, but B is missing from its membership until B fetches again. This was already so before 14.
  - A merged event's id is the id of its first record. If the first source drops it while another source still returns it, the old row goes and the event comes back under the other source's id. The event stays, but a selection on the old id is lost.
