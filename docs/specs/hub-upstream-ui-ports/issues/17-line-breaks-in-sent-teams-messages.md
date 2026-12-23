# 17: Line breaks survive sending to Teams

**What to build:** A message typed on several lines arrives in Teams on several lines.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/org_chat/org_message_io.rs`, `crates/xbabel-teams/src/org_chat/message_text.rs`, `crates/xbabel-teams/src/personal_chat.rs`

**Status:** ready-for-agent

**Upstream:** none; found while judging the wave

Teams gets the text as HTML. Without a **CodeBlock** the line feeds go out bare, and HTML reads a bare line feed as a space. An edit already writes `<br>`.

- [ ] Teams **Provider** (`xbabel-teams`), Org: a message without a **CodeBlock** is written with `<br>` for every line feed, in a **Conversation** and in a **Channel**. An empty line stays an empty line.
- [ ] Teams **Provider**, Org: a reply, a message with a mention, and a **ScheduledMessage** do the same. The quote and the mention stay as they are.
- [ ] Teams **Provider**, Personal: a sent message does the same.
- [ ] Teams **Provider**: `&`, `<`, and `>` in the text still arrive as typed characters; a typed `<br>` stays visible text.
- [ ] Teams **Provider**: a **CodeBlock** keeps its line feeds and gains no `<br>`.
- [ ] Teams **Provider**: a message on one line is written as today.
- [ ] **Hub**: a sent message on several lines shows once in the stream, with its line breaks, before and after the history is read again.
- [ ] Headless test at the seam each checkbox names.

## Comments

- `org_message_io.rs` is at 1146 lines. One shared function for all paths replaces the separate calls.
- How Teams shows the bare line feed was read from the code, not seen. Ticket 15 compares in Teams.
