# 02: Inset Workspace Shell, Universal Topbar, and Persistent Live-Meeting / Call Pill

**What to build:** Refactor the outer **Hub** chrome to the **Inset Workspace** layout: a 44px `#0A0C0F` topbar and 52px `#0A0C0F` icon rail framing a rounded (`10px`) `#111419` workspace canvas with a 1px hairline border. The topbar displays the xbabel mark + segmented **Context** switcher (`Alle | Arbeit | Privat`) on the left, a centered `Ctrl+K` universal command bar trigger in the middle, and a persistent **Live-Meeting / Call Pill** (next upcoming **UnifiedEvent** countdown + `Beitreten`, or active **Call** timer + mute + hangup) plus own presence avatar on the right. The 52px icon rail renders the six Lucide section icons with hover tooltips (`1`–`6` keycaps) and a 2px Champagne Gold active indicator bar.

**Blocked by:** 01

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/surface.rs`, `crates/xbabel-app/src/controller/`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/ui_palette.rs`

- [ ] `surface.rs` exposes Inset Workspace geometry tokens (topbar height, 52px rail width, 10px workspace radius, 2px active rail indicator) while preserving the ADR-0020 minimum window floor.
- [ ] `HubController` exposes a topbar **Live-Meeting / Call Pill** view model that switches cleanly between upcoming-meeting countdown (with join action) and active **Call** state (title, elapsed duration, mute toggle, hangup, jump-to-Calls).
- [ ] Global keyboard shortcuts `1`–`6` switch the six rail sections when no text input is focused, and `Ctrl+K` opens the Obsidian-styled command palette modal.
- [ ] Shell chrome (`render_titlebar`, `render_rail`, `render`) paints the `#0A0C0F` frame, segmented **Context** switcher, centered `Ctrl+K` bar, persistent pill, and rounded `#111419` inset workspace.
- [ ] Seam tests on `surface` and `HubController` pass and `./scripts/quality-gate.sh` is green.
