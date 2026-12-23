# 02: Edit an own message

**What to build:** «Bearbeiten» on an own Slack message puts its text into the composer; Enter saves the edit.

**Blocked by:** 01 Show and set reactions

**Touches:** `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-app/src/controller/chats/message_actions.rs`

**Status:** ready-for-agent

- [ ] Slack **Provider** (`xbabel-slack`): an edit sends `chat.update` with channel, `ts`, and text, with `&`, `<`, and `>` escaped.
- [ ] Slack **Provider**: a message Slack marks as edited carries the edited mark.
- [ ] **Hub**: an own Slack message offers «Bearbeiten»; a message of someone else does not.
- [ ] **Hub**: an own Slack message with a mention or a labelled link does not offer «Bearbeiten»; its reactions stay.
- [ ] **Hub**: saving updates the line after the background refresh and shows the edited mark. «Abbrechen» sends nothing.
- [ ] **Hub**: a failed edit keeps the old line, keeps the typed text, and shows the error.
- [ ] **Hub**: editing on Teams stays unchanged.
- [ ] Headless test at the seam each checkbox names.
