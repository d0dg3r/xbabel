# 05: Readable open Conversation

**What to build:** Opening a Slack **Conversation** shows the latest fifty lines, oldest first, with sender names, own lines marked as mine, bot lines named, file-without-text as «Datei», and fenced code as a **CodeBlock**. Successful mark-read clears unread. A Slack mark-read failure still opens the stream, keeps the unread badge, and shows the Slack sentence. Teams open-and-mark stays as it is today. Plain-text send still works.

**Blocked by:** 03 Membership list with Participant names

**Touches:** `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/controller/chats/open_send.rs`

**Status:** ready-for-agent

- [ ] Slack **Provider**: mock history maps `user` to the cached display name, sets `from_self` when `user` equals the stored Slack user id, uses message `username` or «Bot» when there is no user, and uses «Datei» / «File» when there is a file and no text. Fenced code still becomes a **CodeBlock**. The test names `xbabel-slack`.
- [ ] Slack **Provider**: mark-read posts `conversations.mark`. The test names `xbabel-slack`.
- [ ] **Hub**: opening a Slack **Conversation** shows those fifty lines oldest first, with sender names and own lines marked as mine («Du» on a German **Hub**).
- [ ] **Hub**: Slack mark-read success zeros the unread badge.
- [ ] **Hub**: Slack mark-read failure still opens the stream, leaves unread unchanged, and shows the Slack sentence.
- [ ] **Hub**: a Teams **Account** mark-read failure still fails the open; that neighbouring **Provider** stays unchanged.
- [ ] **Hub**: Slack send of plain text appends the line; a failed send keeps the list and sets the error.
- [ ] Headless test at the seam each checkbox names.
