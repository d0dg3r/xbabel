# 15: Google and Outlook fetches read every page

**What to build:** A Google Calendar fetch follows `nextPageToken` and an Outlook/Graph fetch follows `@odata.nextLink` until the window is read completely. Today both read one page (`maxResults=250`, `$top=250`). Since [14](14-sync-removes-events-the-source-no-longer-holds.md) a sync removes stored events the fetch did not return, so an event past the first page would be removed. A page that fails counts the whole source as failed (nothing removed). See [spec](../spec.md).

**Blocked by:** None (14 is merged; ship together with it).

**Touches:** `crates/xbabel-calendar/src/google.rs`, `crates/xbabel-calendar/src/outlook.rs`

**Status:** ready-for-agent

- [ ] `xbabel-calendar` Google: a list answer with `nextPageToken` is followed by a request carrying `pageToken`, and the events of both pages are returned.
- [ ] `xbabel-calendar` Outlook: a list answer with `@odata.nextLink` is followed by a GET of that link, and the events of both pages are returned.
- [ ] `xbabel-calendar`: a failing second page makes the whole source fetch fail.

## Comments

- 2026-12-12: Cut from the open points of 14 (its biggest risk). Guard against a link loop (a page limit, e.g. 50 pages).
