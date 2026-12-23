# 08: Briefing judges browser, 1:1, group, meeting, and chat UI

**What to build:** The briefing command sorts browser, then call-ui, then chat-ui, ahead of remaining shell. The agent skill judges those buckets as `port`, `already`, or `skip` against the **Hub** Chromium pipe, call cockpit, and **Conversation** stream. Cherry-pick of the upstream application shell stays forbidden.

**Blocked by:** 07 Inventory marks browser, call UI, and chat UI.

**Touches:** `scripts/upstream-briefing.sh`, `scripts/test-upstream-briefing.sh`, `.agents/skills/upstream-daily-sync/SKILL.md`, `scripts/test-upstream-daily-sync-docs.sh`

**Status:** done

- [x] Briefing command: a `browser` commit appears after a vendored candidate and before a `shell` commit. The test drives the briefing command.
- [x] Briefing command: a `call-ui` commit appears after a `browser` commit and before a `chat-ui` commit.
- [x] Briefing command: a `chat-ui` commit appears after a `call-ui` commit and before a `shell` commit.
- [x] The skill names `port`, `already`, and `skip` for browser, 1:1 and group **Call** UI, meeting UI, and chat UI, and still stops the daily run at the briefing.
- [x] Headless test at the seam each checkbox names. Fixture inventory, no network.
