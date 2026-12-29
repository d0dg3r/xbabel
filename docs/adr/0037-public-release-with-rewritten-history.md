# Public Release with Rewritten History in a New Repository

xbabel goes public as a **new** GitHub repository `d0dg3r/xbabel`. It carries the full history, rewritten with `git filter-repo`. Real e-mail addresses and names in test fixtures, specs, and spikes, including those of third parties, are replaced by made-up ones (`example.com`, «Jo Example», «Example AG»). The owner is mapped to the GitHub noreply address. Authors and co-authors of commits taken from the upstream library keep their name; their address becomes `contributor-N@example.com` (changed 2026-12-29: the first version of the script credited their work to the owner). The old private repository is renamed to `xbabel-private` and archived. We chose this because the history held personal data of other people, and a force-push into the existing repository would not remove it: GitHub keeps every pull request's commits under `refs/pull/*`, and making the repository public would also publish all PR bodies and review comments.

## Considered Options

- **Publish the existing repository and history as they are:** rejected. The addresses of third parties would become public.
- **Rewrite the history and force-push into the existing repository before making it public:** rejected. Old commits stay reachable through `refs/pull/*`, and PR text stays public. Only GitHub Support can purge them.
- **A new repository with one initial commit:** rejected. The fixtures can be cleaned without it, and the step-by-step history of specs, tickets, and decisions is part of what the project shows.

## Consequences

- Commit SHAs change. SHAs quoted in specs, tickets, and `docs/HANDOFF.md` from before the rewrite point into `xbabel-private`, not into the public repository. Links to pull requests (#1–#68 and later) do the same.
- Local clones, worktrees, and the Forgejo mirror have to be recreated from the new repository. Branches that are not on the new remote are lost to the public history.
- `scripts/check-agent-guardrails.sh` only allows `example.*` domains in fixtures, so personal data does not come back.
- Commits made after the release use the noreply address (`git config user.email`).
