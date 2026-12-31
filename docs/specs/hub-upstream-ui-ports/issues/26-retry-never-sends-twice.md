# 26: Retry never sends a message twice

**What to build:** «Retry» on a **PendingMessage** sends nothing when the first attempt arrived after all. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/chats/pending_messages.rs`, `crates/xbabel-core`, `crates/xbabel-teams`

**Status:** ready-for-agent

**Upstream:** `c706f25b`

- [ ] **Provider** seam: a Teams send carries a message id the **Hub** chose, and a retry carries the same one. Today every post draws a fresh id.
- [ ] **Provider** seam: before a retry goes out, the **Provider** looks the id up in the newest messages. If it is there, the send counts as sent.
- [ ] **Hub**: the line then stands once in the stream, without the «not sent» mark.
- [ ] A **Provider** that cannot look it up behaves as today.
