# 03: Delete with undo

**What to build:** «Löschen» deletes and shows «Nachricht gelöscht · Rückgängig» (C2). See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/controller/chats/message_actions.rs`, `crates/xbabel-app/src/ui_calendar/message_actions.rs`

**Status:** done

- [x] Delete calls `soft_delete_open_message` and keeps the message for undo.
- [x] «Rückgängig» calls `undo_delete_open_message` and clears the bar.

## Comments

Done. Delete calls `soft_delete_open_message` and keeps the message; «Nachricht gelöscht · Rückgängig» calls `undo_delete_open_message`.
