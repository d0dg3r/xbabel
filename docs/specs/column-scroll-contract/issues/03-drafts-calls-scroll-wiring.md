# 03: Drafts & Calls — Policy verdrahten (Lücken)

**What to build:** Drafts list/preview and Calls side / companion consume the same `surface` scroll-ownership names as **Settings**. Where a renderer still uses a whole-stage scroll or is missing the shrink chain so an **OwnScrollbar** pane never scrolls, fix only that gap. Geometry fill, content max-measure, and Calls non-overlap (ADR-0020) stay as they are; this ticket does not redesign cockpits.

**Blocked by:** 01 · Scroll-Owner-Policy auf surface

**Touches:** crates/xbabel-app/src/ui_drafts.rs, crates/xbabel-app/src/ui_call_cockpit.rs

**Status:** ready-for-agent

- [ ] Hub Drafts list and preview consume `surface` **OwnScrollbar** ownership (independent column scrolls; no shared stage scroll for those two panes).
- [ ] Hub Calls side / companion panes that the policy names as **OwnScrollbar** scroll inside their column when content overflows.
- [ ] ADR-0020 Drafts fill and Calls idle non-overlap remain intact (no geometry reopen).
- [ ] Headless tests at the `surface` seam still own the scroll contract; Drafts/Calls wiring consumes it and is not a second automated seam.
