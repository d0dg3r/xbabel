# 03: CodeBlock from Teams

**What to build:** A fenced block and a Teams `<pre>` or `<code>` region become a **CodeBlock** on the message. The words around it stay the message text. Several blocks stay several **CodeBlock**s, in order. The card shows the source in monospace, the language name when one is known, and no language name when none is known. Copy returns the source text and is a text action, not a filled gold button. Syntax colors are muted and are not gold, warning, or error. An unknown language stays plain monospace. Teams Org and Teams Personal both produce that part. A message with no code stays ordinary text.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_chat.rs`, `crates/xbabel-teams/src/personal_chat.rs`, `crates/xbabel-app/src/surface.rs`, `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/ui_calendar.rs`

**Status:** ready-for-agent

- [ ] The core split turns one fenced block, and a Teams `<pre>` or `<code>` region, into one **CodeBlock**, and leaves the surrounding words as the message text. Two blocks stay two **CodeBlock**s, in order. A missing language stays absent. A message with no code gains no **CodeBlock**.
- [ ] The **Hub**, for an open **Conversation** or **Channel**, exposes that **CodeBlock**'s source text and optional language name, and the copyable source is that same text.
- [ ] The **surface** seam paints the code card on the card surface, in monospace. Its syntax colors are not the gold role, not warning, and not error. Copy is a text action, not the filled gold role.
- [ ] Teams Org and Teams Personal each call that split, so a fenced body and a `<pre>` body arrive as a **CodeBlock** on the `ChatLine`. A file, an adaptive card, a reaction, and a GIF on the same line stay those parts.
- [ ] Headless test on the core split, on `HubController`, on the **surface** seam, and on Teams Org and Teams Personal for the checkboxes above.
