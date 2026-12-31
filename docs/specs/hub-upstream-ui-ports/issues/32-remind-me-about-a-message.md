# 32: Remind me about a message

**What to build:** A user asks to be reminded of a Teams message. The reminder is kept in the Teams **Account**, so it is the same on every device, and shows in the reply list of **Today** when it is due. See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 31](31-owner-decisions-from-wave-3.md)).

**Blocked by:** the Today loop on `main` (spec `today-loop`)

**Touches:** `vendor/teams-engine/crates/chatsvc`, `crates/xbabel-teams`, `crates/xbabel-app/src/controller`

**Status:** ready-for-agent

**Upstream:** `a94efbc6`

- [ ] Engine: `message_reminders.rs` is taken with its tests and a ledger row.
- [ ] **Provider** seam: reminders of a Teams Org **Account** are read, set and removed.
- [ ] **Hub**: the message actions offer «Erinnern» with later today, tomorrow and next week.
- [ ] **Hub**: a due reminder stands in the reply list of **Today**; opening it shows the message, and «erledigt» removes it in Teams too.
- [ ] An **Account** whose **Provider** keeps no reminders offers none.
