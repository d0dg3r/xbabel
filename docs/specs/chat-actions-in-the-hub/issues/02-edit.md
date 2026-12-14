# 02: Edit through the composer

**What to build:** «Bearbeiten» fills the composer and sets the edit mode; Enter saves the edit (C2). See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/controller/chats/message_actions.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`

**Status:** done

- [x] Edit hands back the message text and shows «Nachricht bearbeiten» with «Abbrechen».
- [x] `submit_open_composer` in edit mode calls `edit_open_message` and leaves the mode.
- [x] Both send paths call `submit_open_composer`.

## Comments

Done. Edit hands back the text, the composer shows it, and «Nachricht bearbeiten · Abbrechen» stands above it; `submit_open_composer` calls `edit_open_message`. `main.rs` (Enter) and the send button call `submit_open_composer`; the two older send scans in `stream.rs` now look for it.
