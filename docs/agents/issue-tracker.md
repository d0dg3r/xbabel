# Issue tracker: Local Markdown

Issues and specs for this repo live as markdown files under `docs/specs/` (until a remote GitHub/Forgejo tracker is connected).

## Conventions

- One feature per directory: `docs/specs/<feature-slug>/`
- The spec is `docs/specs/<feature-slug>/spec.md`
- Implementation issues are one file per ticket at `docs/specs/<feature-slug>/issues/<NN>-<slug>.md`, numbered from `01`, never a single combined tickets file
- **One `issues/` set per slug.** Before `/to-tickets` or `/implement-spec`, probe the primary checkout **and** `feat/<feature-slug>` (local + `origin`): `git branch --list 'feat/<slug>'`, `git ls-tree -r --name-only feat/<slug> -- docs/specs/<slug>/issues/`, `gh pr list --head feat/<slug>`. Existing tickets on that branch are the SoT — do not publish a parallel renumbered set. A re-slice migrates or replaces those files in place; it does not open a second graph. If every ticket there is `done`, finish/PR (or Wave N+1) instead of re-implementing.
- Resolve a ticket by **number prefix** (`01`, `02`, …) under `issues/` — never invent the slug filename
- Triage state is recorded as a `Status:` line near the top of each issue file (see `triage-labels.md` for the role strings)
- Optional `Touches:` line lists production paths the slice will edit; `/implement-spec` serialises tickets that share a path
- Comments and conversation history append to the bottom of the file under a `## Comments` heading
- **Spec Done.** When every file under `issues/` is `Status: done`, set `docs/specs/<slug>/spec.md` to `**Status:** done`, drop the `` (`ready-for-agent`) `` marker from that slug's row in `docs/specs/README.md`, and update `docs/FEATURES.md` (marking the feature done and linking `specs/<slug>/spec.md`). A spec that stays `ready-for-agent` with every ticket `done` — or a spec missing from `docs/FEATURES.md` — is a frontier bug; `scripts/check-agent-guardrails.sh` fails it on `feat/<slug>`, on `main`, and in CI. A `ticket/*` branch stays green until that close lands on the integration branch.

## Acceptance seams (Hub vs Provider)

A checkbox is done only when a RED→GREEN test exists at the **seam the checkbox names**:

- If the criterion mentions the **Hub** (lists in the shell, send from the UI, Channel open, Call surface, directory Jump, errors shown in the shell), the test must drive `HubController` / Hub UI — Provider-only green does **not** close it
- A story that names a visible control (a rail icon, a button label such as «Hinzufügen») needs a checkbox that names `ui_*.rs` and `main.rs`. The test stays red until those files call the controller method. A headless `HubController` test alone leaves that checkbox open
- If the criterion is pure library behaviour, name the **Provider** (or crate) explicitly in the checkbox text
- A Hub value that comes from a Provider method or from the shell loop is green when the test drives the function the shell calls. For a Provider method, that is the trait's real default or a Provider fixture that already stores the value. `Touches` lists that Provider file or `main.rs`. A test double that implements the method for the test leaves the checkbox open
- Ticket **Done** = every checkbox has its named-seam test green; Status becomes `done` only then

See also [CODING_STANDARDS.md](../../CODING_STANDARDS.md).

## When a skill says "publish to the issue tracker"

Create a new file under `docs/specs/<feature-slug>/` (creating the directory if needed).

## When a skill says "fetch the relevant ticket"

Read the file at the referenced path. The user will normally pass the path or the issue number directly.

## Wayfinding operations

Used by `/wayfinder`. The **map** is a file with one **child** file per ticket.

- **Map**: `docs/specs/<effort>/map.md` (the Notes / Decisions-so-far / Fog body).
- **Child ticket**: `docs/specs/<effort>/issues/NN-<slug>.md`, numbered from `01`, with the question in the body. A `Type:` line records the ticket type (`research`/`prototype`/`grilling`/`task`); a `Status:` line records `claimed`/`resolved`.
- **Blocking**: a `Blocked by: NN, NN` line near the top. A ticket is unblocked when every file it lists is `resolved`.
- **Frontier**: scan `docs/specs/<effort>/issues/` for files that are open, unblocked, and unclaimed; first by number wins.
- **Claim**: set `Status: claimed` and save before any work.
- **Resolve**: append the answer under an `## Answer` heading, set `Status: resolved`, then append a context pointer (gist + link) to the map's Decisions-so-far in `map.md`.
