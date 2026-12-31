# 03: The composer and the message actions have names

**What to build:** Writing, answering, editing, reacting and deleting work from the screen reader. See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/message_actions.rs`, `crates/xbabel-app/src/ui_calendar/voice_composer.rs`, `crates/xbabel-app/src/ui_calendar/chat_request_bar.rs`

**Status:** done

- [x] `ui_*.rs` seam: the text field has the name of its **Conversation**; send, emoji, voice and schedule have names.
- [x] `ui_*.rs` seam: each action of a selected message has a name, and a reaction says whether it is set.
- [x] `ui_*.rs` seam: the bars above the composer (undo, delete question, new chat request) are read, and their buttons can be pressed.

## Notes

- «Set» is known for a reaction only when an own message in the open **Conversation** shows which user the reader is. Otherwise the reaction has a name and no state.
