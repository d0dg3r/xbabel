# 07: All seven README pictures

**What to build:** `scripts/dev/readme-screenshots.sh` builds the **Hub** with `screenshot-fixtures` for the run and adds the three pictures the seed alone cannot make: `chat-open`, `call-cockpit` and `palette`. One run on a clean checkout writes all seven pictures to `docs/screenshots/`. The binary built with the feature stays in the profile's own target dir and is never the one a release ships. See [spec](../spec.md).

**Blocked by:** 03, 05, 06

**Touches:** `scripts/dev/readme-screenshots.sh`, `tools/screenshot-profile/run.sh`, `tools/screenshot-profile/README.md`, `docs/screenshots/`

**Status:** ready-for-agent

- [ ] The script builds with `screenshot-fixtures` into the profile's target dir, not the workspace `target/`.
- [ ] One run writes `today.png`, `calendar-week.png`, `chat-open.png`, `call-cockpit.png`, `palette.png`, `people.png` and `drafts.png`, each 1600×1000 and compressed.
- [ ] `scripts/check-agent-guardrails.sh` stays green.
- [ ] **Manual:** the owner looks at all seven pictures: English UI and content, the open **Conversation** shows the reaction, quoted reply, **CodeBlock** and link, the **Call** Cockpit shows a connected **Call** with the Calendar widget, the palette shows hits for «Anna», and no picture shows a real name, address or account. Noted under `## Comments` with date.
