# 03: Plugin thread + send + mark-read

**What to build:** Open / mark-read / send plain text through `IpcChatProvider` with the same Hub session gates as other chat **Account**s.

**Blocked by:** 02 — Plugin conversations in unified inbox

**Status:** done

- [x] `latest_messages` and `mark_read` RPC round-trip via Hub `open_conversation`.
- [x] `send_text` RPC success updates the open thread; failure keeps the list and sets `chat_error`.
