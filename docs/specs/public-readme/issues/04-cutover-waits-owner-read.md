# 04: Cutover waits; owner reads the page

**What to build:** The public cutover does not start until this README is on `main`. The owner reads the README and the social preview rendered on GitHub and notes approval. See [spec](../spec.md) and [public-release ticket 06](../../public-release/issues/06-cutover.md).

**Blocked by:** 03

**Touches:** `docs/setup/release.md`, `docs/specs/public-release/issues/06-cutover.md`

**Status:** ready-for-human

- [x] The cutover checklist and public-release ticket 06 name this spec as a blocker: freeze waits until the new README is on `main`.
- [x] **Manual:** the owner reads the README rendered on GitHub (private repository or a preview) and the rebuilt social preview, and notes approval under `## Comments` with date.

## Comments

- 2026-12-22 (agent): Status `ready-for-human`. Both boxes are owner steps or a docs change that only matters at cutover; the owner read cannot be done by an agent.
- 2026-12-22 (agent): Work started on the freeze-blocker docs slice. Status stays `ready-for-human`. The owner read is still open.
- 2026-12-22 (agent): The freeze blocker is named. `docs/setup/release.md` and public-release ticket 06 now say freeze waits until the new README is on `main`, and that `feat/public-readme` is merged or dropped. The owner read is still open. Status stays `ready-for-human`.
- 2026-12-22 (owner): Read the README and the social preview on GitHub. Approval: «alles super». Status stays `ready-for-human` until the spec close.
