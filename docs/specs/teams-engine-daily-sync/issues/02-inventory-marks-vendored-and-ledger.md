# 02: Inventory marks vendored paths and ledger rows

**What to build:** Each inventory record says whether the commit touches a vendored engine path and whether the ledger already decided that SHA. A candidate is a commit on `crates/session`, `crates/chatsvc`, `crates/calling`, `vendor/webrtc-sys`, `vendor/libwebrtc`, or `vendor/deep_filter`. Any other path is not a candidate. A SHA already `taken`, `adapted`, or `skipped` in the ledger is marked decided.

**Blocked by:** 01 Inventory lists new upstream commits.

**Touches:** `scripts/upstream-inventory.sh`, `scripts/test-upstream-inventory.sh`

**Status:** done

- [x] Inventory command: a commit that touches `crates/calling` is marked vendored. The test drives the inventory command.
- [x] Inventory command: a commit that touches only an application-shell path is marked not vendored.
- [x] Inventory command: a SHA recorded in the ledger as `taken` is marked already decided.
- [x] Inventory command: a SHA absent from the ledger is marked not decided.
- [x] Headless test at the seam each checkbox names. Fixture repositories, no network.
