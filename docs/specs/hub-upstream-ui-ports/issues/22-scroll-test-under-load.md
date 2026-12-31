# 22: The newest-message test holds under load

**What to build:** `opening_the_open_conversation_again_shows_its_newest_message` gives the same answer on a busy machine as on an idle one. If the **Hub** itself can miss the newest message, that is the defect to repair, not the test. See [spec](../spec.md) and ticket [18](18-conversation-opens-at-the-newest-message.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/tests/stream_message_links.rs`, `crates/xbabel-app/src/controller/tests/stream_scroll.rs`

**Status:** done

- [x] The cause is named: test setup or **Hub**.
- [x] **Hub** seam: the test passes 50 times in a row while the other tests of the crate run.

## Comments

- 2026-12-29 (agent): Failed once in the full test run for PR #107, with load above 50: `stream-message-59` had no bounds (`stream_scroll.rs:54`). Afterwards green 8 times alone and 3 times with its group. PR #107 changes nothing in `crates/`.
- 2026-12-31: The cause was the **Hub**. **Today** opened a row by its id alone, and two Teams **Account**s can list the same id. Under load the list of the second **Account** landed first; its row had loaded nothing, so the stream was empty. Ticket [21](21-row-state-is-kept-by-account.md) had already made **Today** pass the **Account**; the test `opening_it_again_stays_on_its_account_when_the_other_one_is_listed_first` now holds that without load. With the old call it fails with the message of 2026-12-29.
- 2026-12-31: The original test passed 60 times in a row, started together with three full runs of the crate (load 45), and 600 times alone with 48 at once.
