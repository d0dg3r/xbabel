# 01: Inventory lists new upstream commits

**What to build:** A maintainer can run the inventory command against a fixture upstream repository and see every non-merge commit after the cursor, each with SHA, subject, and touched paths. A commit at or before the cursor does not appear. A missing upstream tip exits non-zero.

**Blocked by:** None (can start immediately).

**Touches:** `scripts/upstream-inventory.sh`, `scripts/test-upstream-inventory.sh`

**Status:** done

- [x] Inventory command: given a fixture repository whose `main` has one commit after the cursor, stdout names that commit's SHA, subject, and touched path. The test drives the inventory command.
- [x] Inventory command: a commit that is the cursor, or an ancestor of the cursor, is absent from stdout.
- [x] Inventory command: a merge commit after the cursor is absent from stdout.
- [x] Inventory command: when the upstream tip cannot be read, the command exits non-zero.
- [x] Headless test at the seam each checkbox names. Fixture repositories, no network.
