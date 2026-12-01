# 04: Plain-text send

**What to build:** The user can send plain text in an open Matrix **Conversation**; failures keep the cached list and show an error.

**Blocked by:** 03 — Thread latest page + mark-read + E2EE fallback

**Status:** done

- [x] Hub `send_text` reaches the Matrix `ChatProvider` for that **Account**.
- [x] Failed send leaves cached conversations intact and surfaces the error.
