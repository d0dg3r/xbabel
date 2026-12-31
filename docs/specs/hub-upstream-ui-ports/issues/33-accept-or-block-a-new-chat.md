# 33: Accept or block a chat from somebody new

**What to build:** A Teams **Conversation** that somebody new started says so above the composer, with «Annehmen» and «Blockieren». See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 31](31-owner-decisions-from-wave-3.md)).

**Blocked by:** None (can start immediately)

**Touches:** `vendor/teams-engine/crates/chatsvc`, `crates/xbabel-teams`, `crates/xbabel-app/src/controller/chats`, `crates/xbabel-app/src/ui_calendar`

**Status:** done

**Upstream:** `e1525c49`

- [x] Engine: `chat_requests.rs` is taken with its tests and a ledger row, without the VIP part if it is not needed.
- [x] **Provider** seam: a **Conversation** says that it is a request, and accept and block reach Teams.
- [x] **Hub**: until it is accepted, no read receipt goes out, and the composer sends nothing.
- [x] **Hub**: blocking asks once before it is done. When Teams refuses, the line stays and says so.

## Comments

- 2026-12-31: Teams Personal has no such requests in its list and is not covered. Blocking the person who added the user to a Group is not offered: the engine part of it was not taken. Not seen with a real request yet, so ticket [15](15-owner-live-check.md) stays the place for it.
