---
name: implement-spec
description: "Implement the result of /to-spec and /to-tickets in code."
disable-model-invocation: true
---

You have been provided a spec. This spec should have tickets associated with it, describing how to implement the spec.

The issue tracker should have been provided to you. If not, tell the user to run `/setup-matt-pocock-skills`.

The goal is the entire spec implemented on a single **integration branch**, with every ticket resolved the way the issue tracker closes work.

The tickets are not a list of steps. They are a **task graph** with blocking relationships between them. This means there is always a **frontier** of tickets which are ready to be grabbed.

Delegate all hands-on work, including debugging, to subagents, each started with a fresh context window.

Communication to and from subagents should be sparse. Communicate primarily through **context pointers**: to the spec, tickets, research notes, and previous commits. Don't duplicate information already available via pointers.

**Implementer subagents** should be run in the background where possible for maximum concurrency.

## Ticket paths

Resolve tickets only via `docs/specs/<feature-slug>/issues/<NN>-*.md` (number prefix). Never invent the slug.

## Seams

Each checkbox names its seam (`docs/agents/issue-tracker.md`). Under `/implement-spec`, that checkbox **is** the confirmed `/tdd` seam — do not invent a lower Provider seam for a Hub-named criterion.

## Steps

1. Read the spec and tickets to understand the task graph.

2. **Probe existing integration (hard stop).** For slug `feat/<slug>`, run the issue-tracker probe (`git branch --list`, `git ls-tree` of `docs/specs/<slug>/issues/` on that branch, `gh pr list --head feat/<slug>`). **Done when** you record one outcome:
   - **Branch missing** → create it in step 4.
   - **Branch exists, tickets still open** → adopt that branch as the integration branch; work the remaining frontier only (do not re-ticket or re-implement `done` slices).
   - **Branch exists, every ticket `done`** → skip implementers; jump to quality gate, code-review if needed, and PR (step 9–10). Do not create a second ticket graph.

3. (optional) Use an **exploration subagent** to conduct any exploration required by the tickets - relevant codebase files or external documentation. Ensure the exploration subagent can save files - it should save its markdown notes in a directory outside the repo, accessible by all future subagents. This lets **implementer subagents** focus on implementation rather than exploration.

4. Create or adopt the integration branch. Record its exact name (e.g. `feat/<slug>`). Prefer a dedicated worktree; never commit until `git branch --show-current` equals that recorded name (hard stop on mismatch — do not continue a compound shell after a failed `git worktree add`). If the issue tracker closes work through PRs, or the user asks for one, open a draft PR after the first merge in step 6 (a branch with no commits ahead of main can't open one), marked as closing the spec and tickets. With a GitHub `origin`, that means `gh pr create --draft` after the first successful merge unless the user said local-only.

5. Use a fresh **implementer subagent** for each ticket, each in its own worktree on its own branch. Each implementer subagent:
   - confirms its worktree is based on the integration branch before starting, and resets onto it if not;
   - runs `eval "$(./scripts/worktree-prep.sh)"` once in that worktree. Stdout is the `export CARGO_TARGET_DIR=…` line; the directory is `target-shared/<branch>`, never the bare `target-shared` folder and never a private `target-*`. Never stash or commit `target*`; **discard** `Cargo.lock` path-dep noise — never commit it from a ticket worktree. Cargo starts only after that script exits 0;
   - before the first test, a ticket that states a rail order still quotes every section `HubController::area_rail` returns on the integration tip. A shipped section absent from that order stops the ticket;
   - runs **one** `cargo` process against that branch directory. A second worktree on a different branch has its own directory and may compile at the same time. A waiting lock on the same directory is the signal to wait, not to open another target dir;
   - claims the ticket (`Status: claimed`) **on the ticket branch only** — do not land claim chores on the integration branch;
   - calls the Skill tool with `tdd` to build the ticket;
   - reports **done** only after: feature commit(s), integration tip merged into the ticket branch, `./scripts/check-agent-guardrails.sh`, `./scripts/quality-gate.sh` green, and ticket `Status: done` with checkboxes `[x]`

6. Once an **implementer subagent** completes, merge its work to the integration branch with a **merger subagent** (or the orchestrator acting as merger). Completion criteria before merge:
   - `git status --short` in the ticket worktree is empty (after discarding lock noise) and `git rev-parse HEAD` equals the reported commit;
   - the checkout that runs the merge has `git branch --show-current` equal to the recorded integration branch name — if the primary checkout is on another feature, open a throwaway merge worktree on the integration branch and merge there;
   - prefer `git merge --ff-only`; if tips **diverged**, merge with a merge commit (resolve conflicts), then verify `git merge-base --is-ancestor <reported-sha> <integration-branch>`.
   - A new domain type joins the single `pub use` list in `crates/xbabel-core/src/lib.rs`. A conflict that is only that list, or only the controller import list in `crates/xbabel-app/src/main.rs`, keeps every name from both sides.
   If the implementer is silent after its last gate terminal but the ticket branch is clean, tip-synced, and the issue file is `Status: done`, treat it as mergeable (do not wait forever on a hung «done» report).
   - After `git merge-base --is-ancestor <reported-sha> <integration-branch>`, run `./scripts/worktree-prep.sh --clean` in the integration worktree. That deletes the merged ticket's `target-shared` dir. The ticket worktree stays until step 10.

7. If this changes the **frontier** of available tickets, kick off more **implementer subagents**. **One cargo writer per directory (hard stop):** only one worktree runs `cargo` against a given `target-shared/<branch>` directory at a time. A second ready ticket on another branch may compile into its own directory. Before that second implementer, `df` on the primary checkout shows at least 20 GB free. Below that, run `./scripts/worktree-prep.sh --clean` in the integration worktree, then wait only if free space is still under 20 GB. **Hot-file serialisation (hard stop):** before launching, read each candidate ticket's `Touches:` line; if two ready tickets list the same path (especially `ui_*.rs`, `main.rs` shell, or a shared `surface.rs` hunk), run only one until it is merged — do not parallelise overlapping `Touches`.

8. Once all tickets are complete, call the Skill tool with `code-review` on the integration branch (fixed point = branch the integration diverged from). Fix the hard findings in a single fresh **implementer subagent**. Judgement calls stay in the review text.

9. **Close the spec (hard stop).** After the review fix (if any) is on the integration tip and every ticket file is `Status: done`, close it as **Spec Done** in `docs/agents/issue-tracker.md` describes (spec status, `docs/specs/README.md` marker, `docs/FEATURES.md`). Commit that on the integration branch; `./scripts/check-agent-guardrails.sh` green. If a draft PR exists, rewrite its body (keeping the closing references), comment the code review's reports on it and mark it ready for review. Otherwise report the integration branch. If step 4 owed a GitHub draft PR and none exists yet, open it here before reporting.

10. Clean up all **implementer subagent** worktrees, then delete the local ticket branches from the integration worktree: `git -C <integration-worktree> branch -d <ticket-branch>` after `git -C <integration-worktree> merge-base --is-ancestor <tip> HEAD`. `git branch -d` uses the HEAD of the checkout it runs in, so the same command in a different feature checkout reports the branch unmerged. Every compound shell starts with `export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:$PATH"`.

## Worktrees

A worktree stays until its ticket branch is clean and the reported commit is the tip.

- Prep with `eval "$(./scripts/worktree-prep.sh)"` (see step 5). Each branch compiles into `target-shared/<branch>`. One `cargo` process uses a given directory at a time.
- Groundwork / spike copies: keep **separate** trees (`docs/specs/<slug>/` vs `spikes/<slug>/`). Never mirror both into one temp folder name.
- The merger merges only after `git status --short` in that worktree is empty and `git rev-parse HEAD` equals the commit the implementer reported.
- Do not `worktree remove`, delete the ticket branch, or check out another branch in that worktree while the implementer is still writing.
- Step 10 runs only after: the review-fix implementer (if any) has merged, every implementer worktree is clean, and every reported ticket tip is an ancestor of the integration branch (`git merge-base --is-ancestor <tip> <integration-branch>`).
