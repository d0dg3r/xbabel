# 08: OAuth loopback waits for the real callback

**What to build:** The Google sign-in loopback answers unrelated requests with 404 and keeps waiting; a `/callback` with a wrong `state` gets the failure page and the wait continues; the expected callback ends the wait with the code or with Google's error (audit A30). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-calendar/src/google.rs`

**Status:** ready-for-agent

- [ ] `xbabel-calendar` loopback: a connection that sends `GET /favicon.ico` first, then the expected callback, ends the wait with the code.
- [ ] `xbabel-calendar` loopback: a connection that opens and closes without a request (browser preconnect), then the expected callback, ends the wait with the code.
- [ ] `xbabel-calendar` loopback: a callback with a wrong `state`, then the expected callback, ends the wait with the code.
- [ ] `xbabel-calendar` loopback: a callback with the expected `state` and `error=access_denied` ends the wait with an error at once.
