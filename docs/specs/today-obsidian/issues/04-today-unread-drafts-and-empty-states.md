# 04: Today Unread Column, Avatars & Drafts Polish

**What to build:** Upgrade the right-hand Unread **Conversation**s column and Babelfish **DraftProposal** card (`render_today_unread`, `render_today_drafts_preview` in `crates/xbabel-app/src/ui_calendar.rs`, and helpers in `crates/xbabel-app/src/controller/today.rs`):
- Render the Unread section inside a `#14181F` (`Panel`) card with header (`LucideIcon::MessageSquare`, localized title, Champagne total-unread count pill).
- Render each unread row as a distinct `#191E27` (`Elevated`) interactive card with hover highlight, circular monogram avatar + provider micro-badge, **Conversation** title, preview snippet, and Champagne unread count pill.
- Render a calm centered icon empty state (`LucideIcon::MessageSquare`) when there are no unread messages.
- Polish `render_today_drafts_preview` inside a `#14181F` (`Panel`) card with `LucideIcon::Sparkles` header, Champagne draft count pill, `#191E27` preview rows, and Champagne-tint action button.

**Blocked by:** 01

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/surface.rs`

- [ ] Hub-seam tests verify unread total count and monogram/provider badge data for `TodayUnreadColumn` rows.
- [ ] `crates/xbabel-app/src/ui_calendar.rs` renders the Unread panel header, elevated rows with monogram + provider micro-badge, centered icon empty state, and polished Babelfish drafts card.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
