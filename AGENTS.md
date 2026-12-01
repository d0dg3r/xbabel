# xbabel — Agent Instructions

xbabel is a focused desktop communication and calendar hub written in Rust (GPUI), uniting Microsoft Teams (Org & Personal), Jitsi, Google Meet, SIP/VoIP, Zoom, Slack, Matrix, Nextcloud Talk/BBB, and unified calendars (Outlook/Teams, Google Calendar, CalDAV/iCloud, ICS).

## Key References

- Domain vocabulary: [GLOSSARY.md](./GLOSSARY.md) — always use these canonical terms; avoid `_Avoid_` synonyms.
- Architecture decisions: [docs/adr/](./docs/adr/)
- Specs & tickets: [docs/specs/README.md](./docs/specs/README.md)
- Prototype spikes: [spikes/README.md](./spikes/README.md)
- Brand assets: [assets/icons/](./assets/icons/)

## Engineering Workflow (AI Hero Skills)

Skills are installed locally under `.agents/skills/`. Cheat sheet (Situation → Skill): [docs/skills.md](./docs/skills.md).

1. **Explore & Design**: `/domain-modeling` (`GLOSSARY.md` + `docs/adr/`), `/codebase-design` (deep modules)
2. **De-risk unknowns**: `/prototype` (throwaway spikes under `spikes/`)
3. **Align & Specify**: `/grill-with-docs` → `/to-spec` → `/to-tickets` (vertical slices under `docs/specs/<feature-slug>/`)
4. **Build & Verify**: `/implement` (uses `/tdd` red-green-refactor) → `/code-review` → `/retro`

## Quality & Security Rules

- **Workflow stays intact / TDD hard stop:** Finishing several tickets in one turn does **not** skip a step. Each slice: one failing test → see RED → only enough code to pass → next. «Mach weiter» / «zu Ende» never waives RED. No fat multi-behavior tests; no production code before a demonstrated failure. Specs and tickets stay ahead of code. Details: `.agents/skills/tdd/SKILL.md` and `.cursor/rules/xbabel.mdc`.
- **Quality gate**: Run `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` before considering any Rust change complete.
- **Zero-token Teams rule**: Never persist Microsoft Teams session tokens or cookies to plain files on disk; follow the isolated browser/WebView session model (ADR-0004).
- **No secret leaks**: Never commit credentials, `.env` files, tokens, or local SQLite databases.
- **Draft-only MCP**: Future MCP tools may read allowed state and create `DraftProposal`s, never send messages or place calls autonomously.

## Agent skills

### Issue tracker

Local markdown files under `docs/specs/<feature-slug>/`. See `docs/agents/issue-tracker.md`.

### Triage labels

Default five canonical triage roles (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context layout (`GLOSSARY.md` + `docs/adr/` at repo root). See `docs/agents/domain.md`.
