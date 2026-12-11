# 05: Cutover checklist and social preview

**What to build:** The release setup document gets a «Public release» section with the cutover checklist of the [spec](../spec.md), in order, with the commands for each step: freeze; rewrite and check; rename the old repository to `xbabel-private` and archive it; create a new private `d0dg3r/xbabel` with the same description; stop for the owner's OK; push `main`; recreate the Forgejo mirror and give the release token access to the new repository only; set local remotes and `user.email` to noreply; tag `v0.1.0` and wait for the Arch package; GitHub settings; owner switches to public. A social preview image at 1280×640 is made from the xbabel lockup and the Today picture of [readme-screenshots](../../readme-screenshots/spec.md).

**Blocked by:** readme-screenshots 07

**Touches:** `docs/setup/release.md`, `assets/social-preview.png` (new), `scripts/dev/public-release/social-preview.sh` (new)

**Status:** done

- [x] The checklist names every step above in that order, marks the two stops (owner's OK before the push, owner flips the public switch), and lists the GitHub settings: topics `rust`, `gpui`, `linux`, `calendar`, `microsoft-teams`, `desktop-app`, `caldav`, `matrix`; social preview; issues on; discussions off; private vulnerability reporting on; quality workflow green with a README badge.
- [x] The checklist says the replacement list is never pasted into a ticket, comment, commit message or chat.
- [x] `assets/social-preview.png` is 1280×640, under 1 MB, and shows no real name, address or account.
- [x] `scripts/check-agent-guardrails.sh` stays green.

## Comments

**2026-12-11:** `docs/setup/release.md` has a «Public release» section with eleven numbered steps in the spec's order, commands for each, the two owner stops (step 5: OK before the push; step 11: owner flips to public), the rule that the replacement list never goes into a ticket, comment, commit message or chat, and the requirement that `feat/teams-personal-presence-read` is merged into `main` before the cutover. Two traps written down: the fine-grained release token follows the repository ID, so after the rename it points at `xbabel-private` until its selection is changed; the old Forgejo mirror carries the old history and is recreated, not repointed. The README quality badge is listed as a pre-freeze item so no commit is needed after the rewrite; it is not on `main` yet. `assets/social-preview.png` (1280×640, about 100 KB after oxipng) is built by `scripts/dev/public-release/social-preview.sh` from `assets/icons/xbabel-lockup.svg` and `docs/screenshots/today.png` (ImageMagick + rsvg-convert, Inter); it shows only the made-up fixture people.
