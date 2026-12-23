# 17: Line breaks survive sending to Teams

**What to build:** A message typed on several lines arrives in Teams on several lines.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/org_chat/org_message_io.rs`, `crates/xbabel-teams/src/org_chat/message_text.rs`, `crates/xbabel-teams/src/personal_chat.rs`, `crates/xbabel-app/src/controller/chats/pending_messages.rs`

**Status:** done

**Upstream:** none; found while judging the wave

Teams gets the text as HTML. Without a **CodeBlock** the line feeds go out bare, and HTML reads a bare line feed as a space. An edit already writes `<br>`.

- [x] Teams **Provider** (`xbabel-teams`), Org: a message without a **CodeBlock** is written with `<br>` for every line feed, in a **Conversation** and in a **Channel**. An empty line stays an empty line.
- [x] Teams **Provider**, Org: a reply, a message with a mention, and a **ScheduledMessage** do the same. The quote and the mention stay as they are.
- [x] Teams **Provider**, Personal: a sent message does the same.
- [x] Teams **Provider**: `&`, `<`, and `>` in the text still arrive as typed characters; a typed `<br>` stays visible text.
- [x] Teams **Provider**: a **CodeBlock** keeps its line feeds and gains no `<br>`.
- [x] Teams **Provider**: a message on one line is written as today.
- [x] **Hub**: a sent message on several lines shows once in the stream, with its line breaks, before and after the history is read again.
- [x] Headless test at the seam each checkbox names.

## Comments

- `org_message_io.rs` is at 1146 lines. One shared function for all paths replaces the separate calls.
- Channel messages, replies, mentions, and **ScheduledMessage**s now also send a fenced **CodeBlock** as one; before, only plain Org and Personal messages did.
- Teams gives an own message back with other spaces and empty lines than were typed. The **Hub** therefore matches its echo by the words, or the message would show twice until Teams confirms it.
- How Teams shows the bare line feed was read from the code, not seen. Ticket 15 compares in Teams.
- Not solved here: a sent **CodeBlock** stands after all text, and a typed `<code>` or `<pre>` becomes a **CodeBlock**. Plain messages did this before; replies, mentions, **Channel** messages, and **ScheduledMessage**s now do it too. The stream of the **Hub** splits the same way, so both have to change together in a follow-up ticket.
