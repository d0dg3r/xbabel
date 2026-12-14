# 05: Load older messages

**What to build:** «Ältere Nachrichten laden» at the top of the stream calls `load_older_open_lines` (C4). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/chats/message_actions.rs`, `crates/xbabel-app/src/ui_calendar/message_actions.rs`

**Status:** done

- [x] The label on Teams **Account**s in German and English, none elsewhere.
- [x] The stream draws the button and older lines come before the shown ones.

## Comments

Done. «Ältere Nachrichten laden» / «Load older messages» on Teams streams calls `load_older_open_lines`, which no longer is test-only.
