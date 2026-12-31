# 26: Retry never sends a message twice

**What to build:** «Retry» on a **PendingMessage** sends nothing when the first attempt arrived after all. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/chats/pending_messages.rs`, `crates/xbabel-core`, `crates/xbabel-teams`

**Status:** done

**Upstream:** `c706f25b`

- [x] **Provider** seam: a Teams send carries a message id the **Hub** chose, and a retry carries the same one. Today every post draws a fresh id.
- [x] **Provider** seam: before a retry goes out, the **Provider** looks the id up in the newest messages. If it is there, the send counts as sent.
- [x] **Hub**: the line then stands once in the stream, without the «not sent» mark.
- [x] A **Provider** that cannot look it up behaves as today.

## Comments

- 2026-12-31: `SendAttempt` in `xbabel-core` is the id and whether it is a retry. In Teams Org and Personal `send_once.rs` puts it on the post and looks through the 200 newest messages before a retry. It holds for texts, replies and voice messages.
- When the messages cannot be read, a retry sends nothing and the line stays «not sent»: a missing message is easier to see than a double one.
