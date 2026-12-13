# 08: OAuth loopback waits for the real callback

**What to build:** The Google sign-in loopback answers unrelated requests with 404 and keeps waiting; a `/callback` with a wrong `state` gets the failure page and the wait continues; the expected callback ends the wait with the code or with Google's error (audit A30). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-calendar/src/google.rs`

**Status:** done

- [x] `xbabel-calendar` loopback: a connection that sends `GET /favicon.ico` first, then the expected callback, ends the wait with the code.
- [x] `xbabel-calendar` loopback: a connection that opens and closes without a request (browser preconnect), then the expected callback, ends the wait with the code.
- [x] `xbabel-calendar` loopback: a callback with a wrong `state`, then the expected callback, ends the wait with the code.
- [x] `xbabel-calendar` loopback: a callback with the expected `state` and `error=access_denied` ends the wait with an error at once.

## Comments

- 2026-12-13: Done. `wait_for_code` classifies each connection (`CallbackAnswer`): no request is closed, a path other than `/callback` gets 404, a `/callback` without the expected `state` gets the failure page, and only the expected `state` ends the wait. Tests in `crates/xbabel-calendar/tests/oauth_loopback.rs`: favicon, preconnect and wrong-state went RED (the wait ended on the first connection) then GREEN; the declined-consent test is a guard that was green on arrival. `oauth_loopback_failed_page_has_no_german_default` now sends `access_denied` with the expected `state`; with a wrong `state` it would wait for the timeout.
