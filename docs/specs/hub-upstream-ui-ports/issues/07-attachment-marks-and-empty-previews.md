# 07: Attachment marks and empty previews

**What to build:** No Teams message shows a raw `<attachment …>` mark. A list row whose last message has no words says what it is: «Bild», «Datei», or «Gelöschte Nachricht».

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/org_chat/message_text.rs`, `crates/xbabel-teams/src/org_chat/org_message_io.rs`, `crates/xbabel-teams/src/personal_chat/personal_message.rs`, `crates/xbabel-core/src/domain.rs`, `crates/xbabel-slack/src/`, `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/controller/interface_language/copy_teams.rs`

**Status:** done

**Upstream:** `5d275d39` (attachment marks, previews)

- [x] Teams **Provider** (`xbabel-teams`): a plain-text message in Org and Personal loses exactly the mark `<attachment id="…"></attachment>`, in the stream and in the latest line. Any other text with angle brackets stays as typed.
- [x] Teams **Provider**: editing such a message writes the mark back unchanged, or the message offers no edit.
- [x] Teams **Provider**: a last message with only a picture, only a file, or deleted is reported as that kind, in Org and Personal. One with words keeps its words.
- [x] **Hub**: the row shows «Bild», «Datei», or «Gelöschte Nachricht» (English: "Image", "File", "Deleted message"), with «Du:» before it for an own message.
- [x] **Hub**: Slack's file row still reads «Datei» and uses the same path.
- [x] **Hub**: system messages still give no preview.
- [x] Headless test at the seam each checkbox names.

## Comments

- `org_message_io.rs` is at 1146 lines.
- Voice messages are left out: no recorded payload exists in the tree. Ticket 15 collects one.
- The branch `feat/teams-edit-keeps-content` changes the edit path in the same files. Whichever lands second is brought up to date first.
- The latest line of a message without words is a marker (`LatestContent` in `xbabel-core`). The **Hub** and the MCP tools show it as a word.
- An edit is offered only when the mark is the reference to a quoted message at the start or the end; it is written back there.
- The **Personal** list now reads its last message as the Org list does: plain text keeps its brackets, an emoji shows, a system message gives no preview.
- A message that arrives live also sets «Du:», or takes it away.
- No recorded **Personal** list row with a picture, a file or a deletion exists in the tree. Ticket 15 checks one.
- An update of an older message (a reaction, an edit, a deletion) no longer replaces the latest line; a deletion of the newest one shows at once.
- Lines an older version cached with a raw mark are emptied when the store opens, and the next list or archive walk fills them.
