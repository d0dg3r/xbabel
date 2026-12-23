# 05: Teams line breaks and link addresses

**What to build:** A Teams message keeps its paragraphs, lists, and line breaks. A labelled link keeps its address.

**Blocked by:** PR #87 ([network-off-the-chat-mutations](https://github.com/d0dg3r/xbabel/pull/87)) merged into `main`

**Touches:** `crates/xbabel-teams/src/org_chat/org_message.rs`

**Status:** done

- [x] Teams **Provider** (`xbabel-teams`): paragraphs, breaks, and list items each start a new line in Org and Personal messages. Blank lines do not pile up.
- [x] Teams **Provider**: a labelled link becomes «label (address)»; a link whose label is its address shows it once.
- [x] Teams **Provider**: **CodeBlock**s, emojis, images, files, and cards stay as they are today.
- [x] Teams **Provider**: the latest line in the list stays one line, and calendar descriptions stay unchanged.
- [x] **Hub**: opening a Teams **Conversation** shows a two-paragraph message on two lines.
- [x] Headless test at the seam each checkbox names.

## Comments

- Link handling lives in `crates/xbabel-teams/src/org_chat/message_text.rs`, for reading and for editing.
- Editing an own Org message: the composer shows the text with its line breaks and «label (address)». The save writes line breaks as `<br>`. A «label (address)» left untouched is written back as the link, read from the message before the write; if that read fails, nothing is written. Editing still drops mentions, images, **CodeBlock**s and formatting, as before this ticket.
- A live or just sent message can show «label (address)» in the latest line of the list until the next list refresh, which shows the label only. Ticket 06 has the link targets to close this.
