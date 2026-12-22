# 06: Open Conversation refreshes every minute

**What to build:** While a Slack **Conversation** stays open, the **Hub** refreshes its latest fifty lines in the background on the same one-minute cadence as list enrichment. Slack still has no «Ältere Nachrichten laden» control.

**Blocked by:** 05 Readable open Conversation

**Touches:** `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/hub_tick.rs`

**Status:** ready-for-agent

- [ ] Slack **Provider**: a background latest-page refresh returns the newest fifty lines without blocking the caller. The test names `xbabel-slack`.
- [ ] **Hub**: with a Slack **Conversation** open, a later minute applies new mock lines to the open stream. The one-second tick does not call Slack history on the caller.
- [ ] **Hub**: «Ältere Nachrichten laden» stays absent for that Slack **Conversation**. A Teams **Conversation** still offers it.
- [ ] Headless test at the seam each checkbox names.
