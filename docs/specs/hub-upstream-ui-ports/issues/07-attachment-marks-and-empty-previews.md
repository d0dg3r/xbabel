# 07: Attachment marks and empty previews

**What to build:** No Teams message shows a raw `<attachment …>` mark. A list row whose last message has no words says what it is: «Bild», «Datei», or «Gelöschte Nachricht».

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/org_chat/message_text.rs`, `crates/xbabel-teams/src/org_chat/org_message_io.rs`, `crates/xbabel-teams/src/personal_chat/personal_message.rs`, `crates/xbabel-core/src/domain.rs`, `crates/xbabel-slack/src/`, `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/controller/interface_language/copy_teams.rs`

**Status:** ready-for-agent

**Upstream:** `5d275d39` (attachment marks, previews)

- [ ] Teams **Provider** (`xbabel-teams`): a plain-text message in Org and Personal loses exactly the mark `<attachment id="…"></attachment>`, in the stream and in the latest line. Any other text with angle brackets stays as typed.
- [ ] Teams **Provider**: editing such a message writes the mark back unchanged, or the message offers no edit.
- [ ] Teams **Provider**: a last message with only a picture, only a file, or deleted is reported as that kind, in Org and Personal. One with words keeps its words.
- [ ] **Hub**: the row shows «Bild», «Datei», or «Gelöschte Nachricht» (English: "Image", "File", "Deleted message"), with «Du:» before it for an own message.
- [ ] **Hub**: Slack's file row still reads «Datei» and uses the same path.
- [ ] **Hub**: system messages still give no preview.
- [ ] Headless test at the seam each checkbox names.

## Comments

- `org_message_io.rs` is at 1146 lines.
- Voice messages are left out: no recorded payload exists in the tree. Ticket 15 collects one.
- The branch `feat/teams-edit-keeps-content` changes the edit path in the same files. Whichever lands second is brought up to date first.
