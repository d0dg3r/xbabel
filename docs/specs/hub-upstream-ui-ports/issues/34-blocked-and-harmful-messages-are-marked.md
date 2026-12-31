# 34: Blocked and possibly harmful messages are marked

**What to build:** A message that the organisation blocked, or that Teams calls possibly harmful, carries a mark that says so. See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 31](31-owner-decisions-from-wave-3.md)).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams`, `crates/xbabel-core`, `crates/xbabel-app/src/ui_calendar`

**Status:** ready-for-agent

**Upstream:** `f4aca01d`, only the mark of `b87beb8a`

- [ ] **Provider** seam: both states are read from the message as Teams sends it. A message without them is unchanged.
- [ ] **Hub**: the mark stands on the message in the stream, in both languages.
- [ ] The **Hub** offers neither «send anyway» nor «report to the admin» (owner decision).
