# 01: A selected message shows its actions; reactions

**What to build:** Messages carry their id; clicking one selects it; the **Hub** lists its actions; the three reactions reach the **Provider** (C3). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/stream.rs`, `crates/xbabel-app/src/controller/chats/message_actions.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/message_actions.rs`

**Status:** done

- [x] `PreparedMessage.id`.
- [x] `open_message_actions`: Reply and reactions on every live message, Edit and Delete on own ones, none on a deleted message or a non-Teams **Account**.
- [x] A reaction calls `add_open_reaction` with the Teams key.
- [x] The stream selects a message on click and draws its action bar.

## Comments

Done. `PreparedMessage.id`; `controller/chats/message_actions.rs` with `select_open_message`, `open_message_actions` and `run_open_message_action`; Teams keys `like`, `heart`, `laugh`. The stream row selects on click and draws the bar from `ui_calendar/message_actions.rs`. Tests in `message_actions_tests.rs`; RED checked by switching the actions off.
