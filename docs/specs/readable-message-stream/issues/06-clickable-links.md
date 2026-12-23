# 06: Clickable links on every Provider

**What to build:** A web link in any open **Conversation** or **Channel** opens in the browser. A labelled link shows only its label.

**Blocked by:** 01 Slack text reads as text; 03 Day dividers; 05 Teams line breaks and link addresses

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-teams/src/org_chat/org_message.rs`, `crates/xbabel-app/src/controller/stream.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`

**Status:** done

- [x] Slack and Teams **Provider**s (`xbabel-slack`, `xbabel-teams`): a labelled link carries its target beside the text, and the address in brackets from 01 and 05 is gone.
- [x] **Hub**: bare `http` and `https` addresses in Teams, Slack, Matrix, Talk, and plugin lines become links. Trailing punctuation is not part of the address.
- [x] **Hub**: opening a link goes through the existing web-only opener; `file:`, `mailto:`, and custom schemes do not open.
- [x] **Hub**: a failed open shows on the chat status line.
- [x] **Hub**: text inside a **CodeBlock** does not become a link.
- [x] **Hub** UI: the stream file paints links as clickable and shows the target on hover. A click opens the link and does not select the message.
- [x] **Hub**: links are found when the stream is prepared, not on each paint.
- [x] Headless test at the seam each checkbox names.

## Comments

- A chat line carries `links` (`MessageLink`: byte range of the words, target) beside its plain body. The Slack and Teams **Provider**s set them; bare addresses are read by the **Hub** in `controller/stream_links.rs`, once per message.
- A web link reads as its label. A labelled address that cannot be opened (mail, phone, any other scheme) stays «label (address)» in the stream, so that no address is lost; its target beside the text keeps the label from being read as an address. The latest line in the list shows the label only.
- Editing an own Org message now always reads the message first, because the composer no longer shows whether it holds a link. A label left alone is written back as its link. A changed or removed label leaves no link. If the message cannot be read, nothing is written.
- The chat panel inside a **Call** is out of scope of the spec: it shows the label of a web link and offers no click.
