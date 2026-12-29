# 06: Cutover

**What to build:** The public release itself, following the checklist of ticket 05. Every running branch is merged or dropped, nothing is merged after the freeze, the history of `main` is rewritten and checked, the old repository becomes `xbabel-private` and is archived, the rewritten `main` goes to a new private `d0dg3r/xbabel`, the mirror and release token follow it, `v0.1.0` is released, GitHub is set up, and the owner switches the repository to public. See [spec](../spec.md) and [ADR-0037](../../../adr/0037-public-release-with-rewritten-history.md).

**Blocked by:** 01, 02, 03, 04, 05, every ticket of [readme-screenshots](../../readme-screenshots/spec.md), and [public-readme](../../public-readme/spec.md) (freeze waits until the new README is on `main`)

**Touches:** none (operations only)

**Status:** ready-for-human

- [ ] **Manual:** freeze declared; `feat/obsidian-craft-pass-2`, `feat/teams-personal-presence-read`, `feat/readme-screenshots`, `feat/public-release`, and `feat/public-readme` merged into `main` or dropped, each noted. Freeze waits until the new README is on `main`.
- [ ] **Manual:** the rewrite script ran on `main` and its final check is clean.
- [ ] **Manual:** the old repository is `xbabel-private` and archived; a new private `d0dg3r/xbabel` exists.
- [ ] **Manual:** the agent stopped and the owner gave the OK in the session before the push; `main` is pushed.
- [ ] **Manual:** Forgejo mirror recreated, release token limited to the new repository, local remotes and `user.email` on noreply.
- [ ] **Manual:** `v0.1.0` released with the Arch package and `SHA256SUMS`; the README install command works against it.
- [ ] **Manual:** GitHub settings done as listed in ticket 05; quality workflow green.
- [ ] **Manual:** the owner switched the repository to public. Each step noted under `## Comments` with date.

## Comments

- 2026-12-11 (agent): Status `ready-for-human`. Tickets 01–05 are done on `feat/public-launch`; every box here is an owner step or needs the owner's OK in the session (freeze, rewrite, push, public switch), so nothing is left for an agent alone. The quality badge that step 1 of `docs/setup/release.md` wants on `main` before the freeze is now in the README badge row. Waiting for the owner to start the cutover.
- 2026-12-29 (agent): Preparation, no step of the cutover is done. GitHub Actions does not start jobs (billing), and the owner switched the workflows off; `docs/setup/release.md` now builds the package locally and keeps Actions off in the new repository. `gitleaks` over the whole history: six hits, made-up test tokens and one false alarm. Still needed from the owner: the replacement list on the machine that runs the rewrite, and the look at the seven pictures (readme-screenshots 03, 07, 08).
