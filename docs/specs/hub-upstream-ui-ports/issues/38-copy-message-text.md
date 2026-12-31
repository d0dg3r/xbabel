# 38: Copy the text of a message

**What to build:** The message actions copy the text of a message to the clipboard. See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 16](16-owner-decisions.md)).

**Blocked by:** the Today loop on `main` (same message action files)

**Touches:** `crates/xbabel-app/src/controller/chats`, `crates/xbabel-app/src/ui_calendar/message_actions.rs`

**Status:** ready-for-agent

**Upstream:** `2d3cb4b3`

- [ ] **Hub**: the message actions offer «Text kopieren» / «Copy text» for own and other messages that have text, on every **Provider**.
- [ ] **Hub**: the copied text is what the stream shows, with line breaks and without markup; a quoted reply is not part of it.
- [ ] **Hub**: a message without text, or a deleted one, offers no copy.
- [ ] `ui_*.rs` seam: choosing the action puts the text on the clipboard.
