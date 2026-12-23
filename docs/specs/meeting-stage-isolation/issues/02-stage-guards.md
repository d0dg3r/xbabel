# 02: The MeetingStage opens only https and borrows Teams only for Teams

**What to build:** `ChromiumStage` refuses `http://` links and borrows the running Teams page only for a Teams meeting link on a Teams host. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-stage/src/chromium.rs`, `crates/xbabel-app/src/controller/interface_language/`

**Status:** done

- [x] `xbabel-stage` `open_stage_in_context`: an `http://` link fails with the fixed message and starts no browser.
- [x] `xbabel-stage` `show_borrowed_session`: a Jitsi link, or a Teams label on a foreign host, fails with the fixed message and does not navigate.
- [x] `HubController` catalog: both messages have English copy.

## Comments

- 2026-12-14: RED: the http link spawned, and the foreign borrow tried to navigate. GREEN with `require_https` and the Teams-host check before `navigate_page`. Catalog copy RED, then GREEN.
