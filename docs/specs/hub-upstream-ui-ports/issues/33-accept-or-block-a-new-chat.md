# 33: Accept or block a chat from somebody new

**What to build:** A Teams **Conversation** that somebody new started says so above the composer, with «Annehmen» and «Blockieren». See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 31](31-owner-decisions-from-wave-3.md)).

**Blocked by:** None (can start immediately)

**Touches:** `vendor/teams-engine/crates/chatsvc`, `crates/xbabel-teams`, `crates/xbabel-app/src/controller/chats`, `crates/xbabel-app/src/ui_calendar`

**Status:** ready-for-agent

**Upstream:** `e1525c49`

- [ ] Engine: `chat_requests.rs` is taken with its tests and a ledger row, without the VIP part if it is not needed.
- [ ] **Provider** seam: a **Conversation** says that it is a request, and accept and block reach Teams.
- [ ] **Hub**: until it is accepted, no read receipt goes out, and the composer sends nothing.
- [ ] **Hub**: blocking asks once before it is done. When Teams refuses, the line stays and says so.
