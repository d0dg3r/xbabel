# 01: Slack text reads as text

**What to build:** A Slack line shows names, link labels, and plain characters, in the open **Conversation** and as the latest line in the list.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-slack/src/inbox_enrichment.rs`

**Status:** ready-for-agent

- [ ] Slack **Provider** (`xbabel-slack`): a user mention becomes `@` plus the cached display name; an unknown user falls back to the label Slack sends, then to the user id.
- [ ] Slack **Provider**: channel, user-group, and broadcast mentions become `#name`, `@group`, `@here`, `@channel`, and `@everyone`.
- [ ] Slack **Provider**: a labelled link becomes «label (address)» in the stream; a link without a label becomes its address; a mail link shows the mail address.
- [ ] Slack **Provider**: `&amp;`, `&lt;`, and `&gt;` are decoded after the markup, also inside a **CodeBlock**. Text that a person typed as `<@U123>` stays visible text.
- [ ] Slack **Provider**: decoding a page of fifty lines sends no request per message.
- [ ] Slack **Provider**: `*bold*`, `_italic_`, and `~strike~` stay as typed.
- [ ] **Hub**: the latest line of a Slack **Conversation** in the list is cleaned the same way and shows a labelled link as its label only.
- [ ] **Hub**: opening a Slack **Conversation** through the live **Provider** with mock HTTP shows the cleaned text.
- [ ] Headless test at the seam each checkbox names.
