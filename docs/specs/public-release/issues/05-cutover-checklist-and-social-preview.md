# 05: Cutover checklist and social preview

**What to build:** The release setup document gets a «Public release» section with the cutover checklist of the [spec](../spec.md), in order, with the commands for each step: freeze; rewrite and check; rename the old repository to `xbabel-private` and archive it; create a new private `d0dg3r/xbabel` with the same description; stop for the owner's OK; push `main`; recreate the Forgejo mirror and give the release token access to the new repository only; set local remotes and `user.email` to noreply; tag `v0.1.0` and wait for the Arch package; GitHub settings; owner switches to public. A social preview image at 1280×640 is made from the xbabel lockup and the Today picture of [readme-screenshots](../../readme-screenshots/spec.md).

**Blocked by:** readme-screenshots 07

**Touches:** `docs/setup/release.md`, `assets/social-preview.png` (new)

**Status:** ready-for-agent

- [ ] The checklist names every step above in that order, marks the two stops (owner's OK before the push, owner flips the public switch), and lists the GitHub settings: topics `rust`, `gpui`, `linux`, `calendar`, `microsoft-teams`, `desktop-app`, `caldav`, `matrix`; social preview; issues on; discussions off; private vulnerability reporting on; quality workflow green with a README badge.
- [ ] The checklist says the replacement list is never pasted into a ticket, comment, commit message or chat.
- [ ] `assets/social-preview.png` is 1280×640, under 1 MB, and shows no real name, address or account.
- [ ] `scripts/check-agent-guardrails.sh` stays green.
