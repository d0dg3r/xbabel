# 03: Delete an own message after a question

**What to build:** «Löschen» on an own Slack message asks «Wirklich löschen?» and deletes on the second click.

**Blocked by:** 02 Edit an own message

**Touches:** `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-app/src/controller/chats/message_actions.rs`, `crates/xbabel-app/src/ui_calendar/message_actions.rs`, `crates/xbabel-app/src/controller/interface_language/`

**Status:** done

- [x] Slack **Provider** (`xbabel-slack`): a delete sends `chat.delete` with channel and `ts`.
- [x] **Hub**: the first click sends nothing and changes the label to «Wirklich löschen?» / «Really delete?». The second click deletes.
- [x] **Hub**: selecting another message, clearing the selection, or leaving the **Conversation** resets the question.
- [x] **Hub**: after success the line leaves the stream and no «Rückgängig» appears.
- [x] **Hub**: a failed delete keeps the line and shows the error.
- [x] **Hub**: a message of someone else offers no «Löschen».
- [x] **Hub**: a Teams delete still runs on the first click and shows «Rückgängig».
- [x] **Hub** UI: the action bar paints the question label from the **Hub**.
- [x] Headless test at the seam each checkbox names.
