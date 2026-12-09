# 17: Today unread card names a nameless Conversation

**What to build:** Ticket 04 gave a nameless **Conversation** its **Participant** names, or «Unbenannter Chat» / «Untitled chat», in the Chats, Groups, and **Channels** lists. The **Today** «Ungelesen» / «Unread» card (`today_unread_column()` in `controller/today.rs`, rendered by `ui_calendar/today.rs`) does not use that fallback, so the same **Conversation** shows a blank title and a blank avatar there. Story 16 of the spec says «so that no row is blank». The **Today** row uses the same title rule as the lists (one function, not a copy), and its avatar monogram comes from that title. Found by the screenshot sweep after tickets 01–11 (`01-today-*.png`).

**Blocked by:** None (start after the review-fix branch is merged: it unifies the monogram rule)

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs` (share `conversation_row_title`), `crates/xbabel-app/src/ui_calendar/today.rs`

- [ ] **Hub** (Today unread title): a nameless **Conversation** in `today_unread_column()` carries its **Participant** names, or «Unbenannter Chat» / «Untitled chat» with none — the same string the Groups list shows for it.
- [ ] **Hub** (Today unread avatar): the row's monogram is derived from that title, never empty.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
