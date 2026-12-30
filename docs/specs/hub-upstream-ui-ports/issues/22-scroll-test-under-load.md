# 22: The newest-message test holds under load

**What to build:** `opening_the_open_conversation_again_shows_its_newest_message` gives the same answer on a busy machine as on an idle one. If the **Hub** itself can miss the newest message, that is the defect to repair, not the test. See [spec](../spec.md) and ticket [18](18-conversation-opens-at-the-newest-message.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/tests/stream_message_links.rs`, `crates/xbabel-app/src/controller/tests/stream_scroll.rs`

**Status:** needs-triage

- [ ] The cause is named: test setup or **Hub**.
- [ ] **Hub** seam: the test passes 50 times in a row while the other tests of the crate run.

## Comments

- 2026-12-29 (agent): Failed once in the full test run for PR #107, with load above 50: `stream-message-59` had no bounds (`stream_scroll.rs:54`). Afterwards green 8 times alone and 3 times with its group. PR #107 changes nothing in `crates/`.
