# 07: Inventory marks browser, call UI, and chat UI

**What to build:** Each inventory record names a bucket. A commit on a vendored engine path stays `vendored`. A commit on `crates/browser` or `crates/webview`, or with a sign-in or Firefox subject, is `browser`. A call or meeting UI commit is `call-ui`. A **Conversation** or **Channel** UI commit is `chat-ui`. A theme-only application path stays `shell`.

**Blocked by:** 02 Inventory marks vendored paths and ledger rows.

**Touches:** `scripts/upstream-inventory.sh`, `scripts/test-upstream-inventory.sh`

**Status:** done

- [x] Inventory command: a commit that touches `crates/browser` is marked `browser`. The test drives the inventory command.
- [x] Inventory command: a commit that touches `crates/app-call` is marked `call-ui`.
- [x] Inventory command: a commit that touches `crates/app-composer` is marked `chat-ui`.
- [x] Inventory command: a theme-only commit on `crates/app` stays marked `shell`.
- [x] Inventory command: a commit that touches both `crates/calling` and `crates/browser` stays marked `vendored`.
- [x] Headless test at the seam each checkbox names. Fixture repositories, no network.
