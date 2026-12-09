# 08: Calendar header and inspector

**What to build:** Prefactor first: move the event inspector out of the calendar center file into its own sibling, so the change has room under the 1200-line ceiling. Then «Sync now» becomes a `RefreshCw` icon button with the old label as tooltip, leaving «+ New event» as the one filled primary action. The inspector loses the «INSPECTOR» label and the iCal UID. It names the **CalendarSource** with its colour dot instead of a **Provider** id, shows a small «Nur lesen» / «Read only» badge only for a read-only **UnifiedEvent**, offers RSVP as the segmented control of ticket 01 («Zusagen | Vielleicht | Absagen» / «Accept | Maybe | Decline»), and shows Summarize and Translate as icon buttons.

**Blocked by:** 01, 02

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_calendar/center.rs` (1166 lines: the inspector moves out first), a new inspector sibling under `crates/xbabel-app/src/ui_calendar/`, the calendar controller and its catalog sibling (`crates/xbabel-app/src/controller/catalog_calendar.rs` is frozen: new copy goes to a sibling)

- [ ] The prefactor moves the inspector without behaviour change; existing tests stay green before any visual change.
- [ ] **Hub** (inspector source): the label is the **CalendarSource** name and colour of the selected **UnifiedEvent**, never a **Provider** id.
- [ ] **Hub** (inspector status): a localized «Read only» badge for a read-only **UnifiedEvent**, `None` for a writable one.
- [ ] **Hub** (inspector): no iCal UID and no «INSPECTOR» label in the inspector view data.
- [ ] **Hub** (RSVP): the three localized segments and the active one.
- [ ] The center file renders «Sync now» as an icon button; the new inspector sibling renders the source with its dot, the badge, the RSVP segmented control, and the icon buttons.
- [ ] The allowlist rows of ticket 02 for the inspector are removed.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
