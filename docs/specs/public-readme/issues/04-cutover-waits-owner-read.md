# 04: Cutover waits; owner reads the page

**What to build:** The public cutover does not start until this README is on `main`. The owner reads the README and the social preview rendered on GitHub and notes approval. See [spec](../spec.md) and [public-release ticket 06](../../public-release/issues/06-cutover.md).

**Blocked by:** 03

**Touches:** `docs/setup/release.md`, `docs/specs/public-release/issues/06-cutover.md`

**Status:** ready-for-human

- [ ] The cutover checklist and public-release ticket 06 name this spec as a blocker: freeze waits until the new README is on `main`.
- [ ] **Manual:** the owner reads the README rendered on GitHub (private repository or a preview) and the rebuilt social preview, and notes approval under `## Comments` with date.

## Comments

- 2026-12-22 (agent): Status `ready-for-human`. Both boxes are owner steps or a docs change that only matters at cutover; the owner read cannot be done by an agent.
