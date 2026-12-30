# 06: Cutover

**What to build:** The public release itself, following the checklist of ticket 05. Every running branch is merged or dropped, nothing is merged after the freeze, the history of `main` is rewritten and checked, the old repository becomes `xbabel-private` and is archived, the rewritten `main` goes to a new private `d0dg3r/xbabel`, the mirror and release token follow it, `v0.1.0` is released, GitHub is set up, and the owner switches the repository to public. See [spec](../spec.md) and [ADR-0037](../../../adr/0037-public-release-with-rewritten-history.md).

**Blocked by:** 01, 02, 03, 04, 05, every ticket of [readme-screenshots](../../readme-screenshots/spec.md), and [public-readme](../../public-readme/spec.md) (freeze waits until the new README is on `main`)

**Touches:** none (operations only)

**Status:** done

- [x] **Manual:** freeze declared; `feat/obsidian-craft-pass-2`, `feat/teams-personal-presence-read`, `feat/readme-screenshots`, `feat/public-release`, and `feat/public-readme` merged into `main` or dropped, each noted. Freeze waits until the new README is on `main`.
- [x] **Manual:** the rewrite script ran on `main` and its final check is clean.
- [x] **Manual:** the old repository is `xbabel-private` and archived; a new private `d0dg3r/xbabel` exists.
- [x] **Manual:** the agent stopped and the owner gave the OK in the session before the push; `main` is pushed.
- [x] **Manual:** Forgejo mirror recreated, release token limited to the new repository, local remotes and `user.email` on noreply.
- [x] **Manual:** `v0.1.0` released with the Arch package and `SHA256SUMS`; the README install command works against it.
- [x] **Manual:** GitHub settings done as listed in ticket 05; quality workflow green.
- [x] **Manual:** the owner switched the repository to public. Each step noted under `## Comments` with date.

## Comments

- 2026-12-11 (agent): Status `ready-for-human`. Tickets 01–05 are done on `feat/public-launch`; every box here is an owner step or needs the owner's OK in the session (freeze, rewrite, push, public switch), so nothing is left for an agent alone. The quality badge that step 1 of `docs/setup/release.md` wants on `main` before the freeze is now in the README badge row. Waiting for the owner to start the cutover.
- 2026-12-29 (agent): Preparation, no step of the cutover is done. GitHub Actions does not start jobs (billing), and the owner switched the workflows off; `docs/setup/release.md` now builds the package locally and keeps Actions off in the new repository. `gitleaks` over the whole history: six hits, made-up test tokens and one false alarm. Still needed from the owner: the replacement list on the machine that runs the rewrite, and the look at the seven pictures (readme-screenshots 03, 07, 08).
- 2026-12-29/30 (agent, each GitHub step after the owner's OK in the session): cutover done.
  - Freeze: every open branch merged or dropped; `debug/call-signaling-stop` and `prototype/jitsi-native` stay in the private archive only.
  - Rewrite: 2490 commits became 2487 (three clean-up commits were empty afterwards). No entry of the replacement list left, no owner name, 16 third-party addresses neutralised, same tree as `main`. `gitleaks`: the six known hits, made-up tokens and one false alarm.
  - The old repository is `xbabel-private`, archived. The new `d0dg3r/xbabel` got only `main`.
  - Mirror recreated without a token (the repository is public, so no release token either). Fresh clones and noreply identity on both machines.
  - `v0.1.0`: package built in a clean Arch container, installed and started (`--check`) in another; download without login and checksum work.
  - Settings: topics, issues, private vulnerability reporting, social preview, secret scanning with push protection. Actions is on again; the full quality workflow on `main` is green (run 52636380465).
  - The owner approved the pictures and switched the repository to public on 2026-12-30.
