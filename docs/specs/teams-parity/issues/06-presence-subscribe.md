# 06: Presence subscribe and refresh

**What to build:** Visible Org **Direct** rows are subscribed for live **Presence**. A row without a live update is fetched again after one minute; a row with a live update after five minutes.

**Blocked by:** 01

**Touches:** `crates/xbabel-teams/src/org_chat.rs`, `crates/xbabel-teams/src/org_presence.rs`, `crates/xbabel-app/src/controller/chats.rs`

**Status:** done

- [x] Provider: subscribing the visible participant ids posts the presence subscription body.
- [x] Hub: a participant status older than one minute without a live update is requested again.
