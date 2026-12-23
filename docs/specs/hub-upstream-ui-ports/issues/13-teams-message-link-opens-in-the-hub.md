# 13: A Teams message link opens in the Hub

**What to build:** A click on a link to a Teams message opens that **Conversation** or **Channel** in the **Hub** and scrolls to the message. A link the **Hub** cannot resolve opens in the browser as today.

**Blocked by:** 18 A Conversation opens at the newest message (scroll state)

**Touches:** `crates/xbabel-core/src/teams_message_link.rs` (new), `crates/xbabel-core/src/lib.rs`, `crates/xbabel-app/src/controller/stream_links.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/stream_scroll.rs`

**Status:** ready-for-agent

**Upstream:** `3a639aad` (click in the stream)

- [ ] `xbabel-core`: links of the form `/l/message/<conversation>/<message>` on `teams.microsoft.com` and `teams.cloud.microsoft` give **Conversation** and message id, also percent-encoded. Look-alike hosts and other paths, meeting links among them, give nothing.
- [ ] **Hub**: a click on a link to a listed Teams **Conversation** or **Channel** opens it and opens no browser.
- [ ] **Hub**: if several **Account**s list it, the **Account** of the open **Conversation** wins.
- [ ] **Hub**: a **Conversation** the **Hub** does not list opens in the browser.
- [ ] **Hub** UI: when the message is loaded, the stream scrolls to it. The target waits for the history that opening loads.
- [ ] **Hub**: when the message is not in the loaded history, the chat status line says so and the **Conversation** stays open.
- [ ] **Hub**: an open that starts from the list still shows the newest message.
- [ ] **Hub**: every other web link still opens in the browser.
- [ ] Headless test at the seam each checkbox names.
