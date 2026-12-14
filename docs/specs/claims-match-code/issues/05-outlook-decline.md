# 05: Declining an Outlook Invitation

**What to build:** `decline_on_source` declines an Outlook **Invitation** over Graph (C8). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-calendar/src/sync.rs`

**Status:** done

- [x] `OutlookTeams`: `POST …/events/<id>/decline` with the runtime Graph token; no stored text comes back.

## Comments

Done. `decline_on_source` for `OutlookTeams` reads the runtime Graph token and calls `rsvp_outlook_event(…, Declined)`; it returns `None`. Test `xbabel-calendar/tests/outlook_decline.rs` with a local Graph stand-in, RED against «not implemented». Not checked live against a real Outlook **Invitation**.
