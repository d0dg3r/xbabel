# 05: Channel meeting message id from the join URL

**What to build:** Joining a Teams Org meeting from calendar, **Today**, or a pasted link passes the chat message id when the join URL carries one. A missing id or `0` keeps today's fallback. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call/calling_spec.rs`, `vendor/teams-engine/crates/calling/src/breakout.rs`, `crates/xbabel-app/src/controller/stage.rs`

**Status:** ready-for-agent

- [ ] Join-URL parser: a meetup-join URL with a message id after the meeting conversation id yields that id; missing id or `0` yields none.
- [ ] `xbabel-teams`: `CallTarget::Meeting` carries the optional message id; mapping prefers the target field, else the URL; missing and `0` stay empty so the engine keeps its default meeting message.
- [ ] `HubController`: calendar, **Today**, and pasted-link join pass the same URL path; there is no new join button on a **Channel** post.
- [ ] The cockpit still does not open the **MeetingChat** of a meeting joined by link.
- [ ] Headless test at the seam each checkbox names. The existing mapping test that expects no message id is updated only for URLs that carry a real id.

## Comments
