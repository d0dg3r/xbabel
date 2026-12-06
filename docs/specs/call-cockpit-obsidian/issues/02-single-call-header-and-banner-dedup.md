# 02: Single 36px Call Header & Active-Tab Banner Deduplication

**What to build:** Eliminate the stacked redundant headers above the active **Call** stage:
- Hide the global amber active-call banner in `crates/xbabel-app/src/main.rs` when the active **Hub** section is **Calls** (keep it visible on other tabs).
- Replace the separate `Search DirectoryPerson → Call …` row and `Session window` header row in `crates/xbabel-app/src/ui_call_cockpit.rs` with a single 36px Call header bar containing:
  - Left: **Call** title + compact `signal` quality icon colored by `NetworkLevel` (Good/Poor/Bad) with RTT/Loss tooltip/popover on hover.
  - Right: `user-plus` icon button opening a compact person-search/call popover (using localized user-facing copy instead of `DirectoryPerson`), Lucide icon toggle buttons for `Chat`, `Kalender`, and `Mails` (active in Champagne tint), and a `rotate-ccw` layout-reset icon button.

**Blocked by:** 01

**Status:** done

**Touches:** `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/ui_call_cockpit.rs`, `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/controller/catalog.rs`, `crates/xbabel-app/src/surface.rs`

- [x] A Hub-seam test verifies that the global call banner visibility helper returns hidden when on the **Calls** section and visible on other sections, and `crates/xbabel-app/src/main.rs` wires that helper.
- [x] A Hub-seam test verifies that the person-search placeholder/label in `catalog.rs` contains no raw `DirectoryPerson` token, and `crates/xbabel-app/src/ui_call_cockpit.rs` renders the single 36px header with signal icon, person-search popover toggle, widget icon toggles, and reset icon.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
