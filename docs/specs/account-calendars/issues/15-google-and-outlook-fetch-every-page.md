# 15: Google and Outlook fetches read every page

**What to build:** A Google Calendar fetch follows `nextPageToken` and an Outlook/Graph fetch follows `@odata.nextLink` until the window is read completely. Today both read one page (`maxResults=250`, `$top=250`). Since [14](14-sync-removes-events-the-source-no-longer-holds.md) a sync removes stored events the fetch did not return, so an event past the first page would be removed. A page that fails counts the whole source as failed (nothing removed). See [spec](../spec.md).

**Blocked by:** None (14 is merged; ship together with it).

**Touches:** `crates/xbabel-calendar/src/google.rs`, `crates/xbabel-calendar/src/outlook.rs`

**Status:** done

- [x] `xbabel-calendar` Google: a list answer with `nextPageToken` is followed by a request carrying `pageToken`, and the events of both pages are returned.
- [x] `xbabel-calendar` Outlook: a list answer with `@odata.nextLink` is followed by a GET of that link, and the events of both pages are returned.
- [x] `xbabel-calendar`: a failing second page makes the whole source fetch fail.

## Comments

- 2026-12-12: Cut from the open points of 14 (its biggest risk). Guard against a link loop (a page limit, e.g. 50 pages).
- 2026-12-12: Done. Tests in `crates/xbabel-calendar/tests/paged_fetch.rs` (local mock API, `example.com` names only):
  - Checkbox 1: `a_google_fetch_follows_the_next_page_token_and_returns_the_events_of_both_pages` (the second request line is the first one plus `&pageToken=page-2`).
  - Checkbox 2: `an_outlook_fetch_follows_the_next_link_and_returns_the_events_of_both_pages` (the second request is `GET` of the `@odata.nextLink` path with the same `Bearer`).
  - Checkbox 3: `a_failing_second_outlook_page_leaves_the_source_out_of_the_fetched_sources` and `a_failing_second_google_page_leaves_the_source_out_of_the_fetched_sources`. Both drive `fetch_all_enabled_sources`, so a page error lands in `FetchedCalendar.errors` and the source is not in `synced_source_ids`; the removal of 14 does not run for it.
  - Loop guard: `an_outlook_next_link_that_never_ends_fails_the_fetch`, `a_google_page_token_that_never_ends_fails_the_fetch`.

  **Decisions.**
  - Page cap: 50 pages per fetch (`MAX_PAGES` in `google.rs` and `outlook.rs`, so 12 500 events at 250 per page). A fetch that still has a next page after 50 is an error for that source, not a partial answer.
  - Google: every next page repeats the first query (`singleEvents`, `maxResults`, `timeMin`, `timeMax`) and adds `pageToken`. Outlook: the `@odata.nextLink` is fetched as-is (it carries `$skiptoken` and the window), with the same `Bearer` and `Prefer: outlook.timezone="UTC"`.
  - Any failing page (HTTP, body, JSON) fails the whole fetch; no records of earlier pages are returned. Page reads live in `get_events_page` (Google) and `get_calendar_view_page` (Outlook); the Outlook record mapping moved into `outlook_records`.

  **Outside the Touches line:** none (new test file `tests/paged_fetch.rs`).
