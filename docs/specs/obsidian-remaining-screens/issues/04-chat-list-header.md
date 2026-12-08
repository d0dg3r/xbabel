# 04: Chats, Groups, and Channels list header

**What to build:** `HubController::chat_list_header()` returns the section icon (`MessageSquare` for **Chats**, `Users` for **Groups**, `Hash` for **Channels**) and the number of **Conversation**s or **Channel**s with a non-zero unread count in that section under the active **Context**. `ui_calendar/chat_list_column.rs` renders the icon before the title and a Champagne unread pill after it (muted pill at zero), and turns refresh, new chat, and load more into icon buttons (`RefreshCw`, `Plus`, `ChevronDown`) whose existing labels become tooltips. Cancel for new chat stays a worded button.

**Blocked by:** 01

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/ui_calendar/chat_list_column.rs`

- [x] **Hub** (`HubController::chat_list_header`): icon per section as above.
- [x] **Hub** (`HubController::chat_list_header`): unread total counts only rows of the open section with unread > 0.
- [x] `crates/xbabel-app/src/ui_calendar/chat_list_column.rs` renders the header icon, the unread pill, and the three icon buttons with the existing labels as tooltips.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
