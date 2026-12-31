# xbabel — Agent Instructions

xbabel is a focused desktop communication and calendar hub written in Rust (GPUI), uniting Microsoft Teams (Org & Personal), Jitsi, Google Meet, SIP/VoIP, Zoom, Slack, Matrix, Nextcloud Talk/BBB, and unified calendars (Outlook/Teams, Google Calendar, CalDAV/iCloud, ICS).

## Key References

- Domain vocabulary: [GLOSSARY.md](./GLOSSARY.md) — always use these canonical terms; avoid `_Avoid_` synonyms.
- Architecture decisions: [docs/adr/](./docs/adr/)
- Specs & tickets (live seams): [docs/specs/README.md](./docs/specs/README.md) — before `/to-tickets` or `/implement-spec`, probe `feat/<slug>` + its `issues/` ([issue-tracker](./docs/agents/issue-tracker.md)); HANDOFF is not the seam map
- Feature inventory & roadmap: [docs/FEATURES.md](./docs/FEATURES.md) — updated on every spec close (checked by `scripts/check-agent-guardrails.sh`)
- Milestone notes (not live seam map): [docs/HANDOFF.md](./docs/HANDOFF.md)
- Review judgement calls: [CODING_STANDARDS.md](./CODING_STANDARDS.md)
- Prototype spikes: [spikes/README.md](./spikes/README.md)
- Brand assets: [assets/icons/](./assets/icons/)
- Teams Org **Conversation** pages: `ChatListing` in `vendor/teams-engine/crates/chatsvc` (`first_page_url`, `backwardLink`). A Direct **Participant** email comes from `UserProfiles`, not from the list row.

## Engineering Workflow (AI Hero Skills)

Skills are installed locally under `.agents/skills/`. Cheat sheet (Situation → Skill): [docs/skills.md](./docs/skills.md).

1. **Explore & Design**: `/domain-modeling` (`GLOSSARY.md` + `docs/adr/`), `/codebase-design` (deep modules)
2. **De-risk unknowns**: `/prototype` (throwaway spikes under `spikes/`)
3. **Align & Specify**: `/grill-with-docs` → `/to-spec` → `/to-tickets` (vertical slices under `docs/specs/<feature-slug>/`)
4. **Build & Verify**: `/implement` (uses `/tdd` red-green-refactor) → `/code-review` → `/retro`

## Quality & Security Rules

- **TDD hard stop:** Follow [`.agents/skills/tdd/SKILL.md`](./.agents/skills/tdd/SKILL.md). «Mach weiter» / «zu Ende» never waives RED. Specs and tickets stay ahead of code; Hub-named ticket checkboxes need Hub-seam tests ([issue-tracker](./docs/agents/issue-tracker.md)).
- **Quality gate:** `./scripts/quality-gate.sh` (`cargo … --locked`) before any Rust change is complete. One red/green cycle: `./scripts/cargo-test-one.sh <crate> <test>` (a filter that matches nothing is a failure; it builds only the target holding the test, `--lib`/`--bins`/`--test <file>`, and retries all targets if that misses). At most two xbabel cargo runs share the machine (`scripts/lib/cargo-lock.sh`, `XBABEL_CARGO_LANES`). Mechanical bans: `./scripts/check-agent-guardrails.sh` (glossary IDs, fat tests, Settings catalog / discarded `InterfaceLanguage`, `.child("…")` literals in `ui_*.rs` via `scripts/guard-allowlists/ui-child-literals.txt`, casual «thread» in `docs/specs` and `docs/adr`, a new Hub-controller `allow(dead_code)` or wall-clock read (`scripts/guard-allowlists/controller-wall-clock.txt`), a spec that still says tickets are not cut, Rust file ceiling 1200 via `scripts/guard-allowlists/rust-file-ceilings.txt`). Optional local hook: `git config core.hooksPath .githooks`.
- **implement-spec:** probe existing `feat/<slug>` before creating a branch; merge only while checked out on the recorded integration branch (or a throwaway merge worktree of it); delete ticket branches with `git -C <integration-worktree> branch -d` after each tip is an ancestor of that worktree's HEAD. `eval "$(./scripts/worktree-prep.sh)"` puts cargo in `target-shared/<branch>`; a new one starts as a reflink copy of the most complete dir of the same spec (`feat-<slug>` or `ticket-<slug>-NN`), so dependencies are not rebuilt cold (`XBABEL_TARGET_SEED=<dir>|none` overrides). It then deletes `target-shared/` dirs whose branch is gone or merged into main, and ticket dirs whose tip is in `feat/<slug>` with that ticket `Status: done`, even while the ticket worktree stays (`./scripts/worktree-prep.sh --clean` after each merge; `XBABEL_KEEP_TARGET_DIRS=1` keeps them). A running build is never deleted. One `cargo` process per that directory. Parallel tickets that share one `ui_*.rs` shell file wait. See `.agents/skills/implement-spec/SKILL.md`.
- **Zero-token Teams rule:** Never persist Microsoft Teams session tokens or cookies to plain files on disk; follow the isolated browser/WebView session model (ADR-0004 / ADR-0018).
- **No secret leaks:** Never commit credentials, `.env` files, tokens, or local SQLite databases.
- **Draft-only MCP:** Future MCP tools may read allowed state and create `DraftProposal`s, never send messages or place calls autonomously.

## Agent skills

### Issue tracker

Local markdown files under `docs/specs/<feature-slug>/`. See `docs/agents/issue-tracker.md`.

### Triage labels

Default five canonical triage roles (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context layout (`GLOSSARY.md` + `docs/adr/` at repo root). See `docs/agents/domain.md`.

### File shape

One file, one reason to open it, ceiling 1200 lines. Frozen files only shrink. The sibling for the next change is the code matrix. See `docs/agents/file-shape.md` and `docs/agents/code-matrix.md`.
