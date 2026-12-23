# 13: A Teams message link opens in the Hub

**What to build:** A click on a link to a Teams message opens that **Conversation** or **Channel** in the **Hub** and scrolls to the message. A link the **Hub** cannot resolve opens in the browser as today.

**Blocked by:** 18 A Conversation opens at the newest message (scroll state)

**Touches:** `crates/xbabel-core/src/teams_message_link.rs` (new), `crates/xbabel-core/src/lib.rs`, `crates/xbabel-app/src/controller/stream_links.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/stream_scroll.rs`

**Status:** done

**Upstream:** `3a639aad` (click in the stream)

- [x] `xbabel-core`: links of the form `/l/message/<conversation>/<message>` on `teams.microsoft.com` and `teams.cloud.microsoft` give **Conversation** and message id, also percent-encoded. Look-alike hosts and other paths, meeting links among them, give nothing.
- [x] **Hub**: a click on a link to a listed Teams **Conversation** or **Channel** opens it and opens no browser.
- [x] **Hub**: if several **Account**s list it, the **Account** of the open **Conversation** wins.
- [x] **Hub**: a **Conversation** the **Hub** does not list opens in the browser.
- [x] **Hub** UI: when the message is loaded, the stream scrolls to it. The target waits for the history that opening loads.
- [x] **Hub**: when the message is not in the loaded history, the chat status line says so and the **Conversation** stays open.
- [x] **Hub**: an open that starts from the list still shows the newest message.
- [x] **Hub**: every other web link still opens in the browser.
- [x] Headless test at the seam each checkbox names.

## Comments

- «Listed» is what the list can show: a row that the active **Context** hides opens in the browser. So does a row whose **Account** cannot open it now, for example because it needs a sign-in.
- A link into the open **Conversation** scrolls at once when the message is there, without a new load.
- When the load fails, the target waits for «Retry». The next opening from anywhere drops it.
- A deleted message counts as not in the loaded history, because the stream does not paint it.
- The **Hub** loads no older pages to find the message. It says that the message is not there.
- Ids can repeat across **Account**s. The row, the reply identity, sending, replying and every other action now take the **Account** the row was opened on, also after coming back by the rail; the list and `J`/`K` open the row of the **Account** they show (found in review).
- If the history lands while another row is open, the target is dropped, so no later load moves the stream.
- Not checked: whether Teams Personal copies message links on `teams.live.com`. Such a link opens in the browser (ticket 15).
