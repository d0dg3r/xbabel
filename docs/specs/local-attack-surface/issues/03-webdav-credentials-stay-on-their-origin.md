# 03: WebDAV credentials stay on their origin

**What to build:** CalDAV and CardDAV send Basic auth only over https or to a loopback host, and CalDAV never follows a redirect or `href` to another origin (audit B4). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-calendar/src/caldav.rs`, `crates/xbabel-mail/src/carddav.rs`

**Status:** ready-for-agent

- [ ] `xbabel-calendar` CalDAV: a plain-http URL to a non-loopback host is refused before any request; http to `localhost`, `127.0.0.1` or `::1` is allowed.
- [ ] `xbabel-calendar` CalDAV: a redirect `Location` or a server `href` on another scheme, host or port is refused with a fixed message.
- [ ] `xbabel-mail` CardDAV: a plain-http directory URL to a non-loopback host is refused before any request.

## Comments
