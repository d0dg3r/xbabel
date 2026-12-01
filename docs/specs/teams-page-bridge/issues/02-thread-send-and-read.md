# 02: Thread, send, and mark-read through the page bridge

**What to build:** Opening a **Conversation** shows the latest plain-text page and marks it read. Senden delivers plain text through the same Teams page. A failed send stays a visible error.

**Blocked by:** 01: Conversation list and presence from the Teams page

**Status:** done

- [x] The latest message page for a conversation id comes back as plain-text lines the Hub already parses.
- [x] Plain-text send returns success only when the page accepts it.
- [x] Mark-read returns success for that conversation id.
- [x] A page that cannot send returns a failed command, and the Hub keeps the cached list.
- [x] Tests drive a fixture page through the existing parsers, with no browser and no tokens on disk.
