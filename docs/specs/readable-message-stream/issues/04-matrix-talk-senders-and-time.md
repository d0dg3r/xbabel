# 04: Matrix and Talk senders, own lines, and time

**What to build:** Matrix and Nextcloud Talk lines name their sender, mark the user's own lines, and show their time.

**Blocked by:** 02 Time and five-minute groups for Teams and Slack

**Touches:** `crates/xbabel-matrix/src/lib.rs`, `crates/xbabel-talk/src/lib.rs`

**Status:** done

- [x] Matrix **Provider** (`xbabel-matrix`): lines carry sender id, display name (the id when the name is missing), own-line mark, and origin server time.
- [x] Talk **Provider** (`xbabel-talk`): lines carry actor id, display name (the id when the name is missing), own-line mark, and `timestamp`.
- [x] **Hub**: in a Matrix Group and in a Talk Group, two senders show as two names and form separate groups.
- [x] **Hub**: own Matrix and Talk lines show «Du» on a German **Hub**.
- [x] **Hub**: Matrix and Talk lines show the time their **Provider** stores.
- [x] Matrix **Provider**: the encrypted-room fallback stays unchanged.
- [x] Headless test at the seam each checkbox names.
