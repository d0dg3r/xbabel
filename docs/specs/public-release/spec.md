# Feature Spec: Public Release

**Status:** ready-for-human (tickets 01–05 done; 06, the cutover, is owner-gated)

Carries out [ADR-0037](../../adr/0037-public-release-with-rewritten-history.md). Runs after [readme-screenshots](../readme-screenshots/spec.md), whose README the public repository shows first.

## Problem Statement

The owner wants to make xbabel public on GitHub. The repository is not ready for that. Test fixtures, specs and spikes contain real e-mail addresses and names: the owner's, and those of other people. They are in about 1700 commits of history, not only in the current tree. There is no LICENSE file although the crates say MIT, two vendored Apache-2.0 crates ship without their license text, and one vendored crate has no license file at all. Some files carry the owner's local paths and internal names. Every commit names the owner's private address as author. Making the existing repository public would also publish every pull request's old commits and text, which a force-push cannot remove.

## Solution

The tree is cleaned first: every real address and name in fixtures, specs and spikes becomes a made-up one, consistently, from one replacement list kept outside the repository. A guardrail then allows only made-up e-mail domains in tracked files, so nothing comes back. The missing license texts, a root `LICENSE` and a `SECURITY.md` are added, and local paths and internal names are removed.

A script rewrites the history of `main` with the same replacement list and maps the owner to the GitHub noreply address, while other authors keep their name with a neutral address. After a freeze, the old repository is renamed to `xbabel-private` and archived, and the rewritten `main` is pushed to a new private `d0dg3r/xbabel`. The Forgejo mirror and the release token are pointed at it, `v0.1.0` is released, GitHub is set up (topics, social preview, quality workflow, issues on, discussions off), and the owner switches the repository to public.

## User Stories

1. As a person named in an old fixture, I want my e-mail address and name gone from the public repository and its history, so that my data is not published without my consent.
2. As the owner, I want my private e-mail address out of the fixtures and out of every commit author line, so that it is not harvested from a public repository.
3. As the owner, I want one replacement list for the tree and for the history, so that a real address becomes the same made-up one everywhere.
4. As the owner, I want that list never committed, so that the real addresses it holds do not land in the repository they are removed from.
5. As the owner, I want a guardrail that fails on any e-mail address outside the allowed made-up domains, so that a new fixture cannot bring a real address back.
6. As the owner, I want a named exception list for addresses that must stay, so that the guardrail does not force me to break a legitimate reference.
7. As a user of xbabel, I want a `LICENSE` file at the root, so that I know I may use the code.
8. As a user of xbabel, I want the full license texts of every vendored component, so that the project meets their terms.
9. As a security researcher, I want a `SECURITY.md` that says how to report a vulnerability privately, so that I do not have to open a public issue.
10. As a visitor, I want no local paths or internal host names in the repository, so that the documentation works for me.
11. As the owner, I want a script that rewrites the history with the replacement list and the noreply author, so that the rewrite is repeatable and not a one-off shell session.
12. As the owner, I want that script tested on a throwaway repository, so that I trust it before I run it on 1700 commits.
13. As the owner, I want only `main` in the new repository, so that unfinished and abandoned branches stay private.
14. As the owner, I want a freeze before the rewrite with every running branch merged or dropped, so that no work is stranded on the old history.
15. As the owner, I want a checklist for the cutover, so that renaming, pushing, mirroring, releasing and switching to public happen in the right order.
16. As the owner, I want the agent to stop and ask before the push to the new repository, so that nothing reaches GitHub without my OK.
17. As the owner, I want to flip the public switch myself, so that the irreversible step stays mine.
18. As the owner, I want `v0.1.0` released before the switch, so that the README's install section works from the first visit.
19. As a visitor, I want topics, a social preview and a CI badge, so that the project is findable and looks maintained.
20. As a contributor, I want issues open and discussions off, so that I know where to report.

## Implementation Decisions

- **Replacement list.** A `git filter-repo --replace-text` file kept outside the repository (default `~/.config/xbabel-release/replacements.txt`). Scripts take its path as an argument and refuse a path inside the repository. It maps the owner's addresses to `joe@example.com`, the owner's name in fixtures to «Jo Example», «Example AG» to «Example AG», each third-party address and name to its own made-up one, and the contact MRI in the avatar fixtures to a made-up one.
- **Tree sweep.** A script applies the replacement list to the tracked files of the current tree, the same way the history rewrite will. The tests that use these fixtures stay green after the sweep; the fixtures change, not the behaviour.
- **E-mail guardrail.** `scripts/check-agent-guardrails.sh` scans every tracked text file, including `vendor/`, for e-mail addresses. An address passes when its domain is `example.com`, `example.org`, `example.net` or a subdomain of them, or `users.noreply.github.com`, or when it is listed in a new allowlist under `scripts/guard-allowlists/`. Binary files are skipped.
- **Licenses.** Root `LICENSE` with the MIT text. The full Apache-2.0 text next to the vendored `libwebrtc` and `webrtc-sys`. A license file for the vendored `imap-proto` with the texts its manifest names (MIT and Apache-2.0). The Teams engine NOTICE stays.
- **`SECURITY.md`** asks for reports through GitHub's private vulnerability reporting, not by e-mail.
- **Internal traces.** Local absolute paths become repository-relative. Internal names go from the clone-only scripts. Spikes that captured Teams traffic are checked once more for embedded responses with real identifiers; anything found is replaced or removed.
- **History rewrite script.** Takes the replacement list, the source repository and a target directory. Works on a fresh mirror clone of `main` only, never in the working checkout. Runs `git filter-repo` with `--replace-text` and a mailmap that maps the owner to `d0dg3r <5613114+d0dg3r@users.noreply.github.com>`; other authors and co-authors keep their name and get `contributor-N@example.com`. At the end it searches the rewritten history for every left-hand side of the list and fails if any remains. `git-filter-repo` is a documented dependency; the script fails with one clear line without it.
- **Freeze and branches.** Only `main` goes to the new repository. Before the rewrite, every running branch is merged or dropped, including `feat/obsidian-craft-pass-2`, `feat/teams-personal-presence-read`, `feat/readme-screenshots` and this spec's branch. From the rewrite until the push, nothing is merged.
- **Cutover checklist** in the release setup document, in this order: freeze; rewrite and check; rename the old repository to `xbabel-private` and archive it; create a new private `d0dg3r/xbabel` with the same description; **agent stops for the owner's OK**; push `main`; recreate the Forgejo mirror and give the release token access to the new repository only; set the local remotes and `user.email` to noreply; tag `v0.1.0` and wait for the Arch package; GitHub settings (topics `rust`, `gpui`, `linux`, `calendar`, `microsoft-teams`, `desktop-app`, `caldav`, `matrix`; social preview 1280×640 from the lockup and the Today picture; issues on, discussions off; private vulnerability reporting on; quality workflow green with a README badge); **owner switches to public**.

## Testing Decisions

- Tests check what a script does to files and repositories, not how it does it.
- **E-mail guardrail:** a guardrail test in the style of the existing `scripts/test-guardrail-*.sh` adds a file with a non-example address to a scratch copy and expects the check to fail; it passes with an example address, with a noreply address, and with an allowlisted one.
- **History rewrite script:** a test builds a throwaway repository with two commits whose content and author carry addresses from a test replacement list, runs the script, and expects: no left-hand side in `git log -p --all`, every author and committer on the noreply identity, the same number of commits, and a failure when the list path lies inside the source repository.
- **Tree sweep:** after the sweep the quality gate is green and the e-mail guardrail passes.
- **Manual:** licenses, `SECURITY.md`, the cutover and the GitHub settings are a checklist ticked by the owner, with date, under the cutover ticket's comments.
- **Prior art:** `scripts/test-guardrail-clone-only.sh`, `scripts/test-guardrail-banned-teams-name.sh`.

## Out of Scope

- Moving the release build from Forgejo to GitHub Actions. It can be decided after the release.
- An AUR package.
- Translating the German specs and ADRs.
- Removing old pull requests or commits from GitHub's caches of the old repository; it stays private and archived.
- Contributor licence agreements and a code of conduct.

## Further Notes

- The replacement list holds real addresses. It is never pasted into a ticket, a comment, a commit message or a chat.
- The cutover is the only step in either spec that reaches GitHub. The push needs the owner's explicit OK in the session; the public switch is done by the owner.
