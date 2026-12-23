# 06: Clickable links on every Provider

**What to build:** A web link in any open **Conversation** or **Channel** opens in the browser. A labelled link shows only its label.

**Blocked by:** 01 Slack text reads as text; 03 Day dividers; 05 Teams line breaks and link addresses

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-teams/src/org_chat/org_message.rs`, `crates/xbabel-app/src/controller/stream.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`

**Status:** ready-for-agent

- [ ] Slack and Teams **Provider**s (`xbabel-slack`, `xbabel-teams`): a labelled link carries its target beside the text, and the address in brackets from 01 and 05 is gone.
- [ ] **Hub**: bare `http` and `https` addresses in Teams, Slack, Matrix, Talk, and plugin lines become links. Trailing punctuation is not part of the address.
- [ ] **Hub**: opening a link goes through the existing web-only opener; `file:`, `mailto:`, and custom schemes do not open.
- [ ] **Hub**: a failed open shows on the chat status line.
- [ ] **Hub**: text inside a **CodeBlock** does not become a link.
- [ ] **Hub** UI: the stream file paints links as clickable and shows the target on hover. A click opens the link and does not select the message.
- [ ] **Hub**: links are found when the stream is prepared, not on each paint.
- [ ] Headless test at the seam each checkbox names.
