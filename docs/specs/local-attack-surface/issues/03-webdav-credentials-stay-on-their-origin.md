# 03: WebDAV credentials stay on their origin

**What to build:** CalDAV and CardDAV send Basic auth only over https or to a loopback host, and CalDAV never follows a redirect or `href` to another origin (audit B4). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/web_credentials.rs`, `crates/xbabel-calendar/src/caldav.rs`, `crates/xbabel-mail/src/carddav.rs`

**Status:** done

- [x] `xbabel-calendar` CalDAV: a plain-http URL to a non-loopback host is refused before any request; http to `localhost`, `127.0.0.1` or `::1` is allowed.
- [x] `xbabel-core` rule: credentials follow a redirect or `href` within the origin, or to an https host inside the parent domain (iCloud); never down to http, to a foreign host, or between IP hosts.
- [x] `xbabel-calendar` CalDAV: a redirect `Location` or a server `href` to another origin outside that rule is refused with a fixed message.
- [x] `xbabel-mail` CardDAV: a plain-http directory URL to a non-loopback host is refused before any request.

## Comments

Done. `xbabel_core::web_credentials` (`may_carry_credentials`, `may_follow`, `same_origin`, fixed refusals). CalDAV checks each request URL in `send_webdav_with_redirects` and each joined URL in `resolve_href`; CardDAV checks through `authorize` before every authenticated request. RED: discovery reached the network or the foreign port, and CardDAV sent the request. The iCloud parent-domain exception and its residual risk are in the spec.
