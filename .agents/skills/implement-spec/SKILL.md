---
name: implement-spec
description: "Implement the result of /to-spec and /to-tickets in code."
disable-model-invocation: true
---

You have been provided a spec. This spec should have tickets associated with it, describing how to implement the spec.

The issue tracker should have been provided to you. If not, tell the user to run `/setup-matt-pocock-skills`.

The goal is the entire spec implemented on a single **integration branch**, with every ticket resolved the way the issue tracker closes work.

The tickets are not a list of steps. They are a **task graph** with blocking relationships between them. This means there is always a **frontier** of tickets which are ready to be grabbed.

Start every subagent with a fresh context window.

Communication to and from subagents should be sparse. Communicate primarily through **context pointers**: to the spec, tickets, research notes, and previous commits. Don't duplicate information already available via pointers.

**Implementer subagents** should be run in the background where possible for maximum concurrency.

## Ticket paths

Resolve tickets only via `docs/specs/<feature-slug>/issues/<NN>-*.md` (number prefix). Never invent the slug.

## Seams

Each checkbox names its seam (`docs/agents/issue-tracker.md`). Under `/implement-spec`, that checkbox **is** the confirmed `/tdd` seam — do not invent a lower Provider seam for a Hub-named criterion.

## Steps

1. Read the spec and tickets to understand the task graph.

2. (optional) Use an **exploration subagent** to conduct any exploration required by the tickets - relevant codebase files or external documentation. Ensure the exploration subagent can save files - it should save its markdown notes in a directory outside the repo, accessible by all future subagents. This lets **implementer subagents** focus on implementation rather than exploration.

3. Create the integration branch. If the issue tracker closes work through PRs, or the user asks for one, open a draft PR after the first merge in step 5 (a branch with no commits ahead of main can't open one), marked as closing the spec and tickets.

4. Use a fresh **implementer subagent** for each ticket, each in its own worktree on its own branch. Each implementer subagent:
   - confirms its worktree is based on the integration branch before starting, and resets onto it if not;
   - exports a shared `CARGO_TARGET_DIR` (repo `target-shared/`) so parallel worktrees do not rebuild WebRTC/tract N times; bound concurrent compile-heavy tickets to about two if the machine thrashes;
   - claims the ticket (`Status: claimed`) **on the ticket branch only** — do not land claim chores on the integration branch;
   - calls the Skill tool with `tdd` to build the ticket;
   - reports **done** only after: feature commit(s), integration tip merged into the ticket branch, `./scripts/check-agent-guardrails.sh`, `./scripts/quality-gate.sh` green, and ticket `Status: done` with checkboxes `[x]`

5. Once an **implementer subagent** completes, merge its work to the integration branch with a **merger subagent**. If the implementer is silent after its last gate terminal but the ticket branch is clean, tip-synced, and the issue file is `Status: done`, treat it as mergeable (do not wait forever on a hung «done» report).

6. If this changes the **frontier** of available tickets, kick off more **implementer subagents** to work on the new tickets. This allows for maximum concurrency.

7. Once all tickets are complete, call the Skill tool with `code-review` on the integration branch (fixed point = branch the integration diverged from). Fix all issues raised by the code review in a single fresh **implementer subagent**.

8. If a draft PR exists, mark it ready for review. Otherwise, resolve each ticket the way the issue tracker closes work, and report the integration branch.

9. Clean up all **implementer subagent** worktrees (and delete the local ticket branches after merge). Every compound shell starts with `export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:$PATH"`.

## Worktrees

A worktree stays until its ticket branch is clean and the reported commit is the tip.

- The merger fast-forwards only after `git status --short` in that worktree is empty and `git rev-parse HEAD` equals the commit the implementer reported.
- Do not `worktree remove`, delete the ticket branch, or check out another branch in that worktree while the implementer is still writing.
- Step 9 runs after the review-fix implementer has merged and every implementer worktree is clean.
