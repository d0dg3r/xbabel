# 08: Calendar header and inspector

**What to build:** Prefactor first: move the event inspector out of the calendar center file into its own sibling, so the change has room under the 1200-line ceiling. Then «Sync now» becomes a `RefreshCw` icon button with the old label as tooltip, leaving «+ New event» as the one filled primary action. The inspector loses the «INSPECTOR» label and the iCal UID. It names the **CalendarSource** with its colour dot instead of a **Provider** id, shows a small «Nur lesen» / «Read only» badge only for a read-only **UnifiedEvent**, offers RSVP as the segmented control of ticket 01 («Zusagen | Vielleicht | Absagen» / «Accept | Maybe | Decline»), and shows Summarize and Translate as icon buttons.

**Blocked by:** 01, 02

**Status:** done

**Touches:** `crates/xbabel-app/src/ui_calendar/center.rs` (1166 lines: the inspector moves out first), a new inspector sibling under `crates/xbabel-app/src/ui_calendar/`, the calendar controller and its catalog sibling (`crates/xbabel-app/src/controller/catalog_calendar.rs` is frozen: new copy goes to a sibling)

- [x] The prefactor moves the inspector without behaviour change; existing tests stay green before any visual change.
- [x] **Hub** (inspector source): the label is the **CalendarSource** name and colour of the selected **UnifiedEvent**, never a **Provider** id.
- [x] **Hub** (inspector status): a localized «Read only» badge for a read-only **UnifiedEvent**, `None` for a writable one.
- [x] **Hub** (inspector): no iCal UID and no «INSPECTOR» label in the inspector view data.
- [x] **Hub** (RSVP): the three localized segments and the active one.
- [x] The center file renders «Sync now» as an icon button; the new inspector sibling renders the source with its dot, the badge, the RSVP segmented control, and the icon buttons.
- [x] The allowlist rows of ticket 02 for the inspector are removed. (Ticket 02 seeded none for the inspector: neither «Sources: {sources}» nor «iCal UID: {uid}» matched the scan; both methods are deleted.)
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Done

- Inspector UI: `crates/xbabel-app/src/ui_calendar/inspector.rs`; view data `HubController::event_inspector` in `crates/xbabel-app/src/controller/catalog_calendar/inspector.rs`.
- Tests: `inspector_names_the_calendar_source_and_its_colour_not_the_provider_id`, `read_only_event_carries_a_localized_read_only_badge`, `writable_event_has_no_status_badge`, `inspector_view_data_has_no_ical_uid_and_no_inspector_label`, `rsvp_offers_three_localized_segments_with_the_answer_active`.
