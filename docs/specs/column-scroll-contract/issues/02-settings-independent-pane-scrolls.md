# 02: Settings Studio — unabhängige Pane-Scrolls

**What to build:** On **Settings**, the **Account** master list and the detail / 14-**Provider** catalog pane each own their own vertical scrollbar when content is taller than the column. Area navigation and the stage header stay fixed. At the geometry minimum window height, overflowing master and overflowing detail remain independently reachable — no single stage scrollbar that moves both columns, and no master clip that hides **Account**s without a scrollbar. **Settings** search, area switching, **Account** selection, and catalog mode keep working. ADR-0017 finish and Settings Studio structure stay unchanged.

**Blocked by:** 01 · Scroll-Owner-Policy auf surface

**Touches:** crates/xbabel-app/src/ui_settings.rs, crates/xbabel-app/src/ui_calendar.rs

**Status:** ready-for-agent

- [ ] Hub **Settings** applies the `surface` scroll-ownership policy: master and detail are **OwnScrollbar**; area navigation and stage header are **Never**.
- [ ] Hub **Settings** flex chain lets those columns shrink (`min_h_0` where required) so the named owners actually scroll at minimum window height instead of clipping or growing the window.
- [ ] Hub **Settings** catalog / onboarding content in the right pane uses the detail scroll owner (not a shared stage scroll with the header).
- [ ] Headless tests at the `surface` seam still own the scroll contract; Settings shell wiring consumes it and is not a second automated seam.
