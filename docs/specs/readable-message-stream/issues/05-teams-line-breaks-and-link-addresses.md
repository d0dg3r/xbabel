# 05: Teams line breaks and link addresses

**What to build:** A Teams message keeps its paragraphs, lists, and line breaks. A labelled link keeps its address.

**Blocked by:** PR #87 ([network-off-the-chat-mutations](https://github.com/d0dg3r/xbabel/pull/87)) merged into `main`

**Touches:** `crates/xbabel-teams/src/org_chat/org_message.rs`

**Status:** ready-for-agent

- [ ] Teams **Provider** (`xbabel-teams`): paragraphs, breaks, and list items each start a new line in Org and Personal messages. Blank lines do not pile up.
- [ ] Teams **Provider**: a labelled link becomes «label (address)»; a link whose label is its address shows it once.
- [ ] Teams **Provider**: **CodeBlock**s, emojis, images, files, and cards stay as they are today.
- [ ] Teams **Provider**: the latest line in the list stays one line, and calendar descriptions stay unchanged.
- [ ] **Hub**: opening a Teams **Conversation** shows a two-paragraph message on two lines.
- [ ] Headless test at the seam each checkbox names.
