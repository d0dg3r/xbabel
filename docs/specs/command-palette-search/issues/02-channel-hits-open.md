# 02: Channel hits open

**What to build:** A typed query also finds a cached Teams Org **Channel** and opens it. The row sits after **Conversation**s and before commands, shows the **Channel** title and the **Account**'s **Hub** label, and carries the Kanal badge. Enter opens Kanäle, marks the **Channel** read, and clears only that section's text filter. Failure leaves the current section and the filters alone. **Conversation**s, **UnifiedEvent**s, and the seven commands stay as ticket 01 left them. A **Person** does not appear yet.

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/controller/palette.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/ui_palette.rs`

**Status:** ready-for-agent

- [ ] A typed query on the **Hub** adds eligible **Channel**s after **Conversation**s and before commands, at most eight. Eligible means the **Channel** list would show that Teams Org **Channel** for the **Account**'s **Context**, with the section text filter ignored. The latest line does not match. A Slack, Matrix, or Talk space is not a **Channel** row. Typing does not call a **Provider**.
- [ ] The **Hub** matches a **Channel** title with the same word rule as a **Conversation**: whitespace splits words, punctuation stays, capitals are ignored, umlauts are not folded, and every word must occur. Rank is equal, then prefix, then contains, against the whole query. The same rank is title order.
- [ ] Choosing a visible **Channel** on the **Hub** opens it the way a list click does, including mark-read, and only then switches to Kanäle and clears that section's text filter. Chats, Gruppen, and **Personen** keep their filters and triage. The palette closes. An active **Call** keeps running. **Conversation** open, **UnifiedEvent** search, and the seven commands stay as they are.
- [ ] When the **Channel** is no longer eligible, the **Hub** stays in the current section, keeps every list filter, and uses the not-visible sentence from ticket 01. When the open fails because the **Session** is not ready or the **Provider** is missing, the **Hub** stays, keeps the filters, and shows the message that failure already uses.
- [ ] `ui_palette.rs` renders the **Channel** title, the **Account**'s **Hub** label, and the badge Kanal or Channel, with no unread count and no latest line. `main.rs` still opens this palette on `Ctrl+K` and runs the selected row.
- [ ] Headless test on `HubController` for search and execute. The shell test drives `ui_palette.rs` through the palette `main.rs` already mounts. The test does not open a live **Provider**.
