# 04: The history rewrite script

**What to build:** `scripts/dev/public-release/rewrite-history.sh` takes the replacement list, the source repository and a target directory. It makes a fresh mirror clone of `main` only, never touching the working checkout, and runs `git filter-repo` with `--replace-text` and a mailmap that maps every author and committer to `d0dg3r <5613114+d0dg3r@users.noreply.github.com>`. At the end it searches the rewritten history for every left-hand side of the list and fails if any remains. It fails with one clear line when `git-filter-repo` is missing or the list lies inside the source repository. The release setup document names `git-filter-repo` as a dependency. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `scripts/dev/public-release/rewrite-history.sh` (new), `scripts/dev/public-release/test-rewrite-history.sh` (new), `docs/setup/release.md`

**Status:** ready-for-agent

- [ ] The test builds a throwaway repository with two commits whose content and author carry addresses from a test replacement list, runs the script, and finds no left-hand side in `git log -p --all` of the result.
- [ ] Every author and committer of the result is the noreply identity, and the commit count is unchanged. Tested on the throwaway repository.
- [ ] Only `main` is in the result; a second branch of the throwaway repository is not. Tested.
- [ ] A list path inside the source repository and a missing `git-filter-repo` each stop the script with one clear line and a non-zero exit. Tested.
- [ ] The source repository is unchanged after a run. Tested.
- [ ] The test uses only made-up addresses.
