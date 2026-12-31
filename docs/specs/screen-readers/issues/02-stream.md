# 02: The messages of the stream are read

**What to build:** A screen reader reads each message of the open **Conversation** or **Channel** as one sentence, in order. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/chat_media.rs`, `crates/xbabel-app/src/ui_calendar/voice_note.rs`, the controller file of ticket 01

**Status:** done

- [x] **Hub** seam: the sentence has author, time and text, also for a grouped message that shows no author.
- [x] **Hub** seam: it names picture, file, voice message, card, reactions with their count, edited, deleted and a policy mark.
- [x] `ui_*.rs` seam: the stream is a list; each message is one stop with that sentence; day dividers are read.
- [x] `ui_*.rs` seam: a link, a file and the play button inside a message are stops of their own that can be pressed.
- [x] `ui_*.rs` seam: a card's fields and buttons have names.

## Notes

- The stream shows a file as a chip without an action, so the file is a stop with its name and nothing to press. The same is true for a card: the **Hub** draws its lines, not its buttons.
- A link inside the text is no element of the toolkit. Each link has a control of its own beside the text.
