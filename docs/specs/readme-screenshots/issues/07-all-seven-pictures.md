# 07: All seven README pictures

**What to build:** `scripts/dev/readme-screenshots.sh` builds the **Hub** with `screenshot-fixtures` for the run and adds the three pictures the seed alone cannot make: `chat-open`, `call-cockpit` and `palette`. One run on a clean checkout writes all seven pictures to `docs/screenshots/`. The binary built with the feature stays in the profile's own target dir and is never the one a release ships. See [spec](../spec.md).

**Blocked by:** 03, 05, 06

**Touches:** `scripts/dev/readme-screenshots.sh`, `tools/screenshot-profile/run.sh`, `tools/screenshot-profile/README.md`, `docs/screenshots/`

**Status:** done

- [x] The script builds with `screenshot-fixtures` into the profile's target dir, not the workspace `target/`.
- [x] One run writes `today.png`, `calendar-week.png`, `chat-open.png`, `call-cockpit.png`, `palette.png`, `people.png` and `drafts.png`, each 1600×1000 and compressed.
- [x] `scripts/check-agent-guardrails.sh` stays green.
- [x] **Manual:** the owner looks at all seven pictures: English UI and content, the open **Conversation** shows the reaction, quoted reply, **CodeBlock** and link, the **Call** Cockpit shows a connected **Call** with the Calendar widget, the palette shows hits for «Anna», and no picture shows a real name, address or account. Noted under `## Comments` with date.

## Comments

**2026-12-11 (agent):** `lib/build.sh xbabel-app screenshot-fixtures` builds into `tools/screenshot-profile/target/` only (a feature build ignores `CARGO_TARGET_DIR`). One run of `scripts/dev/readme-screenshots.sh` wrote all seven PNGs, each 1600×1000 and through `oxipng`. Looked at every picture: English UI and content; `chat-open` shows Anna's Direct **Conversation** with the 👍 reaction, the quoted reply, the rust **CodeBlock** (one row per source line now) and the example.com link, Inspector open; `call-cockpit` shows «Call connected · Example Corp» with the AE monogram and the docked «Calendar · Anna Example» widget; `palette` shows «Anna» with an event, a chat and a **Person** hit; the week cards incl. the 30-min ones (13:30 1:1 with Anna, Team stand-up) are readable. Only example.com / example.org names and addresses. Fixed on the way: the Calendar widget title was German in an English **Hub**; a failed live Teams **Session** of the fixture **Account** painted «Teams chats cannot load right now» over `chat-open` and `call-cockpit`; a multi-line **CodeBlock** rendered staggered. `calendar-week` (dev fixtures only) pins the calendar clock to 12:00 of today, so the week picture is the same every run; at 1600×1000 the grid then opens at its furthest scroll, 05:00. Manual box left for the owner.

- 2026-12-11 (agent, spec close): Everything an agent can check is done; the **Manual** box above stays open for the owner, so this ticket stays `ready-for-human`.
- 2026-12-31 (owner): the agent takes the pictures again after the Today loop is on `main` and does the **Manual** check itself.
- 2026-12-31 (agent, for the owner): Looked at all seven. `chat-open` shows the reaction, the quoted reply, the **CodeBlock** and the link; `call-cockpit` a connected **Call** with the Calendar widget; `palette` an event, a chat and a **Person** for «Anna». No real name, address or account. Without video the **Call Cockpit** folds its stage into one line, so the in-call chat takes the room.
