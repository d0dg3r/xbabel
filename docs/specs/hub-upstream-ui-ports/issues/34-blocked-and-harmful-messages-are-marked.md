# 34: Blocked and possibly harmful messages are marked

**What to build:** A message that the organisation blocked, or that Teams calls possibly harmful, carries a mark that says so. See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 31](31-owner-decisions-from-wave-3.md)).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams`, `crates/xbabel-core`, `crates/xbabel-app/src/ui_calendar`

**Status:** done

**Upstream:** `f4aca01d`, only the mark of `b87beb8a`

- [x] **Provider** seam: both states are read from the message as Teams sends it. A message without them is unchanged.
- [x] **Hub**: the mark stands on the message in the stream, in both languages.
- [x] The **Hub** offers neither «send anyway» nor «report to the admin» (owner decision).

## Comments

- 2026-12-31: a blocked message from somebody else reaches the **Hub** without its text, links and pictures; its sender still reads it. The list shows no words of it. A message the organisation only flagged is marked for its sender alone, as in Teams.
- Upstream links help pages of Microsoft in the mark. The **Hub** shows the sentence alone.
