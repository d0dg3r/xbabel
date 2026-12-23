# 03: Briefing in XDG state, ledger stays put

**What to build:** A briefing command reads the inventory, writes a briefing under XDG state, and leaves the ledger file unchanged. Security-looking subjects sort before other vendored candidates; skip-material sorts last. A second run on the same tip rewrites the same briefing. The git tree is not the briefing location.

**Blocked by:** 02 Inventory marks vendored paths and ledger rows.

**Touches:** `scripts/upstream-briefing.sh`, `scripts/test-upstream-briefing.sh`, `vendor/teams-engine/UPSTREAM_CURSOR`

**Status:** done

- [x] Briefing command: after a run, the briefing file exists under the XDG state directory named for this Hub. The test drives the briefing command.
- [x] Briefing command: the ledger file's bytes are identical before and after the run.
- [x] Briefing command: a subject that names a security fix appears before a vendored candidate that does not, and a non-vendored commit appears after both.
- [x] Briefing command: a second run on the same inventory writes a briefing with the same candidate SHAs in the same order.
- [x] Headless test at the seam each checkbox names. Fixture inventory, no network.
